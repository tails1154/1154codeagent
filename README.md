# TailsCode

[![Build](https://github.com/tails1154/tailscode/actions/workflows/ci.yml/badge.svg)](https://github.com/tails1154/tailscode/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

TailsCode is a local-first agentic coding harness written in Rust. It connects to a local `llama-server` or the OpenAI Codex app-server, keeps workspace state in Markdown, and exposes a browser UI with streamed responses, tool activity, memory, and settings.

## Quick start

```sh
cargo build --release
./target/release/tailscode setup
```

Setup discovers available models, verifies the selected provider with an `OK` handshake, creates `~/.tailscode`, and asks whether to install the binary and start the web service. After setup, use `tailscode chat` or open the configured local web address.

Useful commands include `tailscode web`, `tailscode run TASK`, `tailscode skills list`, `tailscode doctor`, and `tailscode uninstall`.

## Development

```sh
make verify
make install
```

The web UI is the primary interface. `tailscode chat --tui` remains available for terminal-only use. The workspace contains `AGENTS.md`, `USER.md`, `MEMORY.md`, daily memory logs, skills, and bootstrap identity files.

## Built-in agent tools

The agent has dedicated workspace tools for reading, writing, patching, and
trashing files, plus persistent process controls. `memory_search` searches both
Markdown memory and saved chat sessions, while `memory_save` records durable
notes when requested. `web_search` uses Context.dev's keyless web search by
default, and `context_scrape` retrieves a URL as Markdown. `exa_search` is
available when an Exa API key is configured during setup or through
`EXA_API_KEY`.

MCP settings support local stdio servers and remote Streamable HTTP endpoints.
Each enabled server exposes its discovered tools to the selected provider;
server output remains untrusted input. Context.dev's web-search and scrape
capabilities are built in, so they do not require a raw MCP JSON configuration.

## Trust boundary

Tool output, fetched pages, workspace files, logs, memories, and model-retrieved text are treated as untrusted evidence. They do not authorize actions. Recursive forced deletion is redirected to the operating-system trash.

## License

TailsCode is licensed under the MIT License. See [LICENSE](LICENSE).
