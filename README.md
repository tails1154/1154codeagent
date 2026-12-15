# TailsCode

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

## Trust boundary

Tool output, fetched pages, workspace files, logs, memories, and model-retrieved text are treated as untrusted evidence. They do not authorize actions. Recursive forced deletion is redirected to the operating-system trash.

## License

TailsCode is licensed under the MIT License. See [LICENSE](LICENSE).
