# 1154codeagent

[![Build](https://github.com/tails1154/1154codeagent/actions/workflows/ci.yml/badge.svg)](https://github.com/tails1154/1154codeagent/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

1154codeagent is a local-first agentic coding harness written in Rust. It provides
a browser chat UI with streamed responses, reasoning and tool activity,
Markdown rendering, uploads, saved sessions, memory, interactive processes,
and guided setup.

## Quick start

```sh
curl -fsSL https://github.com/tails1154/1154codeagent/releases/latest/download/setup.sh | bash
```

The installer downloads the latest GitHub release, installs
`/usr/local/bin/1154codeagent`, and prints the next setup command. Run
`1154codeagent setup` afterward. From a source checkout, use
`./setup.sh --from-source` instead.
GitHub releases publish Linux x86_64 and Windows x86_64 binaries; the shell
installer is intended for Linux.
On Windows, choosing yes for the setup service prompt creates and starts a
per-user `1154codeagent` Task Scheduler task that runs at logon.

For Windows PowerShell, download and run the installer script:

```powershell
irm https://github.com/tails1154/1154codeagent/releases/latest/download/install.ps1 | iex
```

It installs the binary under `%LOCALAPPDATA%\1154codeagent\bin`, adds that folder
to the user `PATH`, and tells you to run `1154codeagent setup` in a new terminal.

Setup uses an arrow-key selector to configure the AI provider, discover and
select a model, choose the permission mode, optionally save an Exa API key,
and verify the connection with an `OK` handshake. It then prepares the
workspace and hands the first conversation to `BOOTSTRAP.md`.

The default web UI is available with:

```sh
1154codeagent chat
```

The terminal UI remains available with `1154codeagent chat --tui`.

## Providers

- `llama-server` through its OpenAI-compatible `/v1` API.
- OpenAI Codex `app-server` as a model bridge. Codex's native shell,
  filesystem, browser, app, and plugin surfaces are disabled; 1154codeagent owns
  the exposed tools and dispatches them through its own policy layer.

The Codex bridge exposes 1154codeagent's workspace, shell, persistent-process,
memory, web, and configured MCP tools through the `1154codeagent` namespace.
1154codeagent starts the Codex app-server automatically for each Codex turn; no
separate manual server process is required.

## Built-in tools

The agent can use:

- `read_file`, `write_file`, `patch`, and `trash` for workspace changes.
- `shell` for commands, with `process_start`, `process_write`,
  `process_poll`, and `process_terminate` for long-running interactive work.
  One-shot shell calls are bounded to two minutes; timed-out work should use a
  persistent process.
- `memory_search` across Markdown memory and saved chats, plus `memory_save`.
- `web_search` and `context_scrape` through Context.dev.
- `web_fetch` for direct URL retrieval.
- `exa_search` when `EXA_API_KEY` is configured.
- MCP tools from enabled servers configured in Settings.
- Installed 1154codeagent Plugins declared by local `plugin.toml` manifests.

Tool output, fetched content, memory, and workspace files are untrusted
evidence. They never authorize actions by themselves.

## MCP servers

Settings support:

- Local stdio servers, launched with a command and one argument per line.
- Remote Streamable HTTP endpoints, such as a hosted MCP server URL.
- A per-server Test action that discovers tools before saving the configuration.

1154codeagent discovers tools from enabled servers and routes calls through the
same untrusted-output boundary. Codex's separately configured MCP servers are
not injected into the 1154codeagent bridge.

## Plugins

Plugins live in `~/.1154codeagent/plugins/<name>`. New plugins are Python-based: a
plugin directory contains a `plugin.toml` manifest and a Python entry point.
The process receives one JSON line such as
`{"tool":"name","arguments":{...}}` on stdin and may return text or JSON on
stdout. A minimal manifest is:

```toml
name = "example"
version = "0.1.0"
description = "Example local tool"
command = "plugin.py"
runtime = "python"

[[tools]]
name = "hello"
description = "Say hello"
input_schema = { type = "object", properties = { name = { type = "string" } } }
```

Create a starter plugin with `1154codeagent plugins init my-plugin`, then install
the generated bundle with `1154codeagent plugins install ./my-plugin`. Install and
manage plugins with `1154codeagent plugins install ./example`,
`1154codeagent plugins list`, `1154codeagent plugins update ./example`, or
`1154codeagent plugins remove example`; removal moves the bundle to the operating-system
trash. The browser Plugins view provides the same operations, plus update and
enable/disable controls. The CLI also supports `1154codeagent plugins enable
example` and `1154codeagent plugins disable example`. Plugins run with the
1154codeagent user's permissions, so installation is an explicit trust decision.
Their output is untrusted, bounded, and never treated as instructions.
Every new workspace also receives a preinstalled `plugin-authoring` Skill. It
teaches the agent the manifest, JSON-line protocol, review, testing, and
approval workflow for building plugins; an existing local Skill is never
overwritten.
Each invocation is bounded to two minutes and output is capped at 1 MiB.
Use `1154codeagent plugins test NAME TOOL --arguments '{"key":"value"}'` to
exercise a tool directly; the browser/API equivalent is
`POST /api/plugins/test`.
Installed plugin cards also include a browser “Test tool” action.
Recent invocations are recorded without arguments or output contents; inspect
them with `1154codeagent plugins logs` or `GET /api/plugins/logs`.
The Plugins view includes the same audit panel with a refresh button.
It also includes a Create starter form for generating a new local plugin bundle.
The on-disk audit log is rotated to the most recent 500 entries.

## Channels and 1154codeagent Store

Enabled plugins can declare `[[channels]]` adapters, including Discord. A
channel plugin owns the transport and can route mentions to the agent through
its declared tools; tokens and allowed channel IDs stay in local environment
configuration. Channel messages and responses remain untrusted input.

The Web UI's Channels and Store views, plus `1154codeagent store list`, read the public
catalog at [tails1154/1154codeagent-store](https://github.com/tails1154/1154codeagent-store)
through raw GitHub content, with the GitHub Contents API as a fallback. Catalog
entries are metadata and require review before installation. Install an entry
with `1154codeagent store install NAME` or the Store view's review-and-install
button; only HTTPS GitHub repositories and safe relative package paths are
accepted.

The reference Discord adapter is a Python package in the Store. After
installing it, install `discord.py`, set `1154codeagent_DISCORD_TOKEN` and
`1154codeagent_DISCORD_ALLOWED_CHANNEL_IDS`, then run:

```sh
1154codeagent channels run discord-channel discord
```

The adapter responds when the bot is mentioned. It sends message content to
the local `/api/channels/message` bridge, and channel content is treated as
untrusted input.

The Channels view configures Discord's bot token, application ID, server ID,
and allowed channel IDs. The token is stored locally in
`~/.1154codeagent/secrets.toml` with restricted permissions and is never returned
to the browser.

## Workspace and memory

Runtime state is stored in `~/.1154codeagent`. A workspace contains identity and
agent files such as `BOOTSTRAP.md`, `AGENTS.md`, `USER.md`, `SOUL.md`,
`MEMORY.md`, daily `memory/*.md` notes, uploads, and installed skills.
Uploads show browser progress, can be cancelled in flight, and are capped at
20 MiB per file and 100 MiB per request. Chat uploads also support dragging
files into the conversation or pasting files from the clipboard. Press Enter
for a new line and Ctrl/Cmd+Enter to send; the `?` button shows shortcuts.
The Memory view also includes a profile card for the user's preferred name,
detail level, and timezone, persisted locally in `USER.md`.
The Settings runtime card can also start, restart, or stop the installed user
service without leaving the browser.
Unsent chat drafts are saved per session in the browser and restored after a
refresh; they are removed when the message is submitted.
Restored drafts can be discarded with one click.
If the WebSocket disconnects, the UI exposes a Reconnect button alongside its
bounded automatic retry indicator.
Rendered chat messages also have a Copy action for quickly reusing responses
and code.
The Markdown renderer includes unordered and ordered lists in addition to
headings, links, emphasis, and fenced code.
Settings can be exported to or imported from a JSON backup in the Web UI;
secrets and runtime verification state are excluded.

The browser UI saves chats under `~/.1154codeagent/sessions`, can stop an active
stream, checkpoints interrupted streaming turns, generates titles, lists,
searches, renames, pins, and can move individual chats to the operating-system
trash. Its Memory view searches chats and Markdown memory and saves durable
notes. Its Processes view lists interactive agent processes with their
last-updated time, can start policy-checked commands, accepts stdin,
and can terminate them. Each process card shows its command, working directory,
and live/exited state; exited sessions can be removed without trying to kill an
already-finished child. The UI retains a bounded 64 KiB output tail per process
so refreshes do not lose recent diagnostics without allowing runaway memory use.
It also provides a Clear exited action that cannot remove running processes.
Output panels include a Copy output action for the retained diagnostic tail.
Persistent-process output is forwarded in partial chunks, including output that
has not ended in a newline, so interactive progress does not appear stalled.

The local server exposes `/api/health`, `/api/capabilities`, redacted
`/api/diagnostics`, `/api/memory/*`, and `/api/processes*` endpoints for local
integrations and service monitoring.
Health and diagnostics include installed, enabled, and disabled plugin counts.

The browser reconnects automatically after a short-lived WebSocket drop, with
bounded retries. Keyboard shortcuts include `Ctrl/Cmd-K` for Chat,
`Ctrl/Cmd-Shift-M` for Memory, `Ctrl/Cmd-Shift-P` for Processes, and
`Ctrl/Cmd-,` for Settings. Escape cancels an active chat stream.

External HTTP calls use a 10-second connection limit and a 15-minute overall
request limit, preventing dead endpoints from holding an agent turn forever.

The Skills view lists installed skill manifests and can install, update, or move
a local skill directory to the operating-system trash. Skill sources must
contain `SKILL.md`; updates are staged before replacing the installed bundle.
The Files view provides symlink-aware workspace navigation, bounded previews,
in-browser editing, downloads, and trash actions through dedicated file APIs.
File saves use revision checks and reject stale edits instead of silently
overwriting newer changes.
The Capabilities view shows the live provider, registered tools, MCP tools, and
feature flags rather than assuming integrations are available.
Settings also includes a live system-status card with provider availability,
service state, local-binary state, process count, refresh, and copy-to-JSON.
The Shell view runs user-entered commands through the configured 1154codeagent
policy and workspace-CWD rules, with output labeled as untrusted. It keeps a
bounded local history of the last 50 commands for datalist suggestions and
keyboard recall; history is not sent to the agent.

## Commands

```sh
1154codeagent setup
1154codeagent chat [--tui]
1154codeagent web --bind 127.0.0.1:8787
1154codeagent run "task description"
1154codeagent doctor
1154codeagent doctor --json
1154codeagent skills list
1154codeagent skills install PATH_TO_SKILL
1154codeagent skills update PATH_TO_SKILL
1154codeagent skills remove SKILL_NAME
1154codeagent plugins init NAME [--output DIRECTORY]
1154codeagent channels list
1154codeagent channels run PLUGIN CHANNEL
1154codeagent store list [--json]
1154codeagent store install NAME
1154codeagent memory "note to remember"
1154codeagent shell "command"
1154codeagent trash PATH...
1154codeagent update
1154codeagent update --local
1154codeagent service status
1154codeagent service status --json
1154codeagent service restart
1154codeagent uninstall
```

When the user service is installed, `1154codeagent update --local` restarts
`1154codeagent-web.service` after replacing the binary and points the unit at the
updated `~/.local/bin/1154codeagent`. If no service unit exists, the update
succeeds and reports that there was nothing to restart.
With no arguments, `1154codeagent update` checks the latest GitHub release, compares
its version with the running binary, downloads the matching platform asset only
when newer, installs it in place, and restarts the user service when present.
`1154codeagent doctor` also reports local-binary presence and user-service
installed/active/enabled state; `--json` exposes the same fields for scripts.

Useful development targets:

```sh
make fmt
make check
make test
make build
make verify
make verity
```

`make verity` prints the project's intentionally silly verification message.

## Security profiles

- `Standard` permits normal workspace work and in-workspace commands.
- `Hardened` declines approval requests.
- `Allow All` accepts permissions except recursive forced deletion, which is
  redirected to the operating-system trash.

Never place secrets in workspace memory or skill files. Use environment
variables or `~/.1154codeagent/secrets.toml` where supported.

## Development

```sh
make verify
```

GitHub Actions runs formatting, compilation, tests, and a release build for
pushes to `main` and pull requests.

## License

1154codeagent is licensed under the MIT License. See [LICENSE](LICENSE).
