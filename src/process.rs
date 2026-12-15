use anyhow::{Context, Result};
use std::{
    collections::HashMap,
    io::Write,
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
};

const OUTPUT_TAIL_LIMIT: usize = 64 * 1024;

pub struct ProcessManager {
    next_id: u64,
    sessions: HashMap<String, ProcessSession>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessDetails {
    pub id: String,
    pub command: String,
    pub cwd: String,
    pub output_tail: String,
    pub running: bool,
}

struct ProcessSession {
    child: Child,
    stdin: ChildStdin,
    output: Receiver<String>,
    command: String,
    cwd: String,
    output_tail: String,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            sessions: HashMap::new(),
        }
    }

    pub fn start(&mut self, command: &str, cwd: &Path) -> Result<String> {
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(command)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("starting process session")?;
        let stdin = child.stdin.take().context("opening process stdin")?;
        let stdout = child.stdout.take().context("opening process stdout")?;
        let stderr = child.stderr.take().context("opening process stderr")?;
        let (sender, receiver) = mpsc::channel();
        spawn_reader("stdout", stdout, sender.clone());
        spawn_reader("stderr", stderr, sender.clone());
        drop(sender);
        let id = format!("process-{}", self.next_id);
        self.next_id += 1;
        self.sessions.insert(
            id.clone(),
            ProcessSession {
                child,
                stdin,
                output: receiver,
                command: command.to_owned(),
                cwd: cwd.display().to_string(),
                output_tail: String::new(),
            },
        );
        Ok(id)
    }

    pub fn len(&self) -> usize {
        self.sessions.len()
    }

    pub fn write(&mut self, id: &str, input: &str) -> Result<String> {
        let session = self
            .sessions
            .get_mut(id)
            .context("unknown process session")?;
        session.stdin.write_all(input.as_bytes())?;
        session.stdin.flush()?;
        Ok(self.poll(id))
    }

    pub fn poll(&mut self, id: &str) -> String {
        let Some(session) = self.sessions.get_mut(id) else {
            return format!("unknown process session: {id}");
        };
        collect_output(session)
    }

    pub fn details(&mut self) -> Vec<ProcessDetails> {
        let mut ids: Vec<_> = self.sessions.keys().cloned().collect();
        ids.sort();
        ids.into_iter()
            .filter_map(|id| {
                let session = self.sessions.get_mut(&id)?;
                collect_output(session);
                let running = session.child.try_wait().ok().flatten().is_none();
                Some(ProcessDetails {
                    id,
                    command: session.command.clone(),
                    cwd: session.cwd.clone(),
                    running,
                    output_tail: session.output_tail.clone(),
                })
            })
            .collect()
    }

    pub fn terminate(&mut self, id: &str) -> Result<String> {
        let mut session = self
            .sessions
            .remove(id)
            .context("unknown process session")?;
        let status = match session.child.try_wait()? {
            Some(status) => status,
            None => session.child.kill().and_then(|_| session.child.wait())?,
        };
        let trailing = collect_output(&mut session);
        Ok(format!("{id} terminated with {status}\n{trailing}"))
    }

    pub fn clear_exited(&mut self) -> usize {
        let ids: Vec<String> = self
            .details()
            .into_iter()
            .filter(|detail| !detail.running)
            .map(|detail| detail.id)
            .collect();
        let mut removed = 0;
        for id in ids {
            if let Some(mut session) = self.sessions.remove(&id) {
                let _ = session.child.try_wait();
                let _ = collect_output(&mut session);
                removed += 1;
            }
        }
        removed
    }
}

fn collect_output(session: &mut ProcessSession) -> String {
    let output = session.output.try_iter().collect::<String>();
    if !output.is_empty() {
        session.output_tail.push_str(&output);
        if session.output_tail.chars().count() > OUTPUT_TAIL_LIMIT {
            session.output_tail = session
                .output_tail
                .chars()
                .rev()
                .take(OUTPUT_TAIL_LIMIT)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
        }
    }
    output
}

fn spawn_reader<R>(label: &'static str, mut stream: R, sender: mpsc::Sender<String>)
where
    R: std::io::Read + Send + 'static,
{
    thread::spawn(move || {
        let mut buffer = [0_u8; 4096];
        loop {
            match stream.read(&mut buffer) {
                Ok(0) => break,
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&buffer[..bytes]);
                    let _ = sender.send(format!("{label}: {text}"));
                }
                Err(error) => {
                    let _ = sender.send(format!("{label} read error: {error}\n"));
                    break;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_process_accepts_input_and_can_terminate() {
        let directory = tempfile::tempdir().expect("tempdir");
        let mut manager = ProcessManager::new();
        let id = manager
            .start(
                "read line; printf 'received:%s\\n' \"$line\"",
                directory.path(),
            )
            .unwrap();
        assert_eq!(manager.len(), 1);
        std::thread::sleep(std::time::Duration::from_millis(25));
        let output = manager.write(&id, "hello\n").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(25));
        let output = format!("{output}{}", manager.poll(&id));
        assert!(output.contains("received:hello"), "output was: {output}");
        let details = manager.details();
        assert_eq!(details[0].id, id);
        assert!(details[0].command.contains("read line"));
        assert_eq!(details[0].cwd, directory.path().display().to_string());
        assert!(!details[0].running);
        assert!(details[0].output_tail.contains("received:hello"));
        assert!(manager.details().iter().any(|detail| detail.id == id));
        assert!(manager.terminate(&id).unwrap().contains(&id));
        assert!(manager.details().is_empty());
        assert_eq!(manager.len(), 0);
    }

    #[test]
    fn clear_exited_removes_only_finished_processes() {
        let directory = tempfile::tempdir().expect("tempdir");
        let mut manager = ProcessManager::new();
        manager.start("printf 'done\\n'", directory.path()).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(25));
        assert_eq!(manager.clear_exited(), 1);
        assert_eq!(manager.len(), 0);
    }

    #[test]
    fn process_output_forwards_partial_chunks_without_waiting_for_newline() {
        let directory = tempfile::tempdir().expect("tempdir");
        let mut manager = ProcessManager::new();
        let id = manager
            .start("printf partial; sleep 1", directory.path())
            .unwrap();
        let mut output = String::new();
        for _ in 0..20 {
            output.push_str(&manager.poll(&id));
            if output.contains("partial") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(output.contains("stdout: partial"), "output was: {output}");
        manager.terminate(&id).unwrap();
    }
}
