use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServerConfig {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool {
    true
}

#[derive(Debug, Clone)]
pub struct ToolDefinition {
    pub server: String,
    pub name: String,
    pub qualified_name: String,
    pub description: String,
    pub input_schema: Value,
}

struct Session {
    child: Child,
    input: ChildStdin,
    reader: BufReader<std::process::ChildStdout>,
}

fn start(server: &ServerConfig) -> Result<Session> {
    let mut child = Command::new(&server.command)
        .args(&server.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("starting MCP server {}", server.name))?;
    let input = child.stdin.take().context("opening MCP stdin")?;
    let stdout = child.stdout.take().context("opening MCP stdout")?;
    Ok(Session {
        child,
        input,
        reader: BufReader::new(stdout),
    })
}

fn send(session: &mut Session, value: Value) -> Result<()> {
    writeln!(session.input, "{value}")?;
    session.input.flush()?;
    Ok(())
}

fn response(session: &mut Session, id: u64) -> Result<Value> {
    loop {
        let mut line = String::new();
        if session.reader.read_line(&mut line)? == 0 {
            anyhow::bail!("MCP server closed stdout")
        }
        let value: Value = serde_json::from_str(&line).context("decoding MCP JSON-RPC")?;
        if value["id"].as_u64() == Some(id) {
            if let Some(error) = value.get("error") {
                anyhow::bail!("MCP server error: {error}")
            }
            return Ok(value);
        }
    }
}

fn initialize(session: &mut Session) -> Result<()> {
    send(
        session,
        json!({
            "jsonrpc":"2.0", "id":1, "method":"initialize",
            "params": {"protocolVersion":"2024-11-05", "capabilities":{}, "clientInfo":{"name":"tailscode","version":env!("CARGO_PKG_VERSION")}}
        }),
    )?;
    response(session, 1)?;
    send(
        session,
        json!({"jsonrpc":"2.0", "method":"notifications/initialized"}),
    )?;
    Ok(())
}

pub fn list_tools(servers: &[ServerConfig]) -> Vec<ToolDefinition> {
    let mut found = Vec::new();
    for server in servers.iter().filter(|server| server.enabled) {
        let Ok(mut session) = start(server) else {
            continue;
        };
        if initialize(&mut session).is_err() {
            let _ = session.child.kill();
            continue;
        }
        let Ok(result) = (|| -> Result<Value> {
            send(
                &mut session,
                json!({"jsonrpc":"2.0", "id":2, "method":"tools/list", "params":{}}),
            )?;
            Ok(response(&mut session, 2)?["result"].clone())
        })() else {
            let _ = session.child.kill();
            continue;
        };
        if let Some(tools) = result["tools"].as_array() {
            for tool in tools {
                let Some(name) = tool["name"].as_str() else {
                    continue;
                };
                found.push(ToolDefinition {
                    server: server.name.clone(),
                    name: name.to_owned(),
                    qualified_name: format!("mcp__{}__{}", server.name, name),
                    description: tool["description"]
                        .as_str()
                        .unwrap_or("MCP tool")
                        .to_owned(),
                    input_schema: tool["inputSchema"].clone(),
                });
            }
        }
        let _ = session.child.kill();
    }
    found
}

pub fn call_tool(
    servers: &[ServerConfig],
    qualified_name: &str,
    arguments: &Value,
) -> Result<String> {
    let prefix = qualified_name
        .strip_prefix("mcp__")
        .context("invalid MCP tool name")?;
    let (server_name, tool_name) = prefix.split_once("__").context("invalid MCP tool name")?;
    let server = servers
        .iter()
        .find(|server| server.enabled && server.name == server_name)
        .context("MCP server is not configured or enabled")?;
    let mut session = start(server)?;
    initialize(&mut session)?;
    send(
        &mut session,
        json!({"jsonrpc":"2.0", "id":3, "method":"tools/call", "params":{"name":tool_name,"arguments":arguments}}),
    )?;
    let result = response(&mut session, 3)?["result"].clone();
    let _ = session.child.kill();
    Ok(serde_json::to_string_pretty(&result)?)
}
