use anyhow::{Context, Result};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
};

pub struct ProcessManager {
    next_id: u64,
    sessions: HashMap<String, ProcessSession>,
}

struct ProcessSession {
    child: Child,
    stdin: ChildStdin,
    output: Receiver<String>,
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
        let Some(session) = self.sessions.get(id) else {
            return format!("unknown process session: {id}");
        };
        session.output.try_iter().collect()
    }

    pub fn snapshots(&mut self) -> Vec<(String, String)> {
        let mut ids: Vec<_> = self.sessions.keys().cloned().collect();
        ids.sort();
        ids.into_iter()
            .map(|id| {
                let output = self.poll(&id);
                (id, output)
            })
            .collect()
    }

    pub fn terminate(&mut self, id: &str) -> Result<String> {
        let mut session = self
            .sessions
            .remove(id)
            .context("unknown process session")?;
        let status = session.child.kill().and_then(|_| session.child.wait())?;
        Ok(format!(
            "{id} terminated with {status}\n{}",
            session.output.try_iter().collect::<String>()
        ))
    }
}

fn spawn_reader<R>(label: &'static str, stream: R, sender: mpsc::Sender<String>)
where
    R: std::io::Read + Send + 'static,
{
    thread::spawn(move || {
        for line in BufReader::new(stream).lines() {
            match line {
                Ok(line) => {
                    let _ = sender.send(format!("{label}: {line}\n"));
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
        assert!(
            manager
                .snapshots()
                .iter()
                .any(|(session, _)| session == &id)
        );
        assert!(manager.terminate(&id).unwrap().contains(&id));
        assert_eq!(manager.len(), 0);
    }
}
