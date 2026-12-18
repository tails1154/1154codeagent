# Changelog

## 1.3.1 — 2026-12-18

### Added

- Added an OpenAI-compatible provider with configurable API URL, model, and
  optional API key in setup and Web UI settings.

## 1.3.0 — 2026-12-18

### Changed

- Renamed the product, executable, service, state directory, UI, installers,
  documentation, and GitHub repositories to RookCode / `rookcode`.
- Renamed the plugin catalog repository to
  `tails1154/rookcode-store`.

## 1.2.6 — 2026-12-17

### Fixed

- Codex app-server startup now resolves Codex installed in user-local paths
  such as `~/.local/bin/codex`, which are commonly absent from service `PATH`.
- Provider diagnostics and model discovery use the same Codex executable
  resolver as live turns.

## 1.2.5 — 2026-12-16

### Changed

- Removed the remaining legacy product-name references from source, UI, docs,
  GitHub metadata, state paths, service names, and installer configuration.
- Renamed the Store catalog repository reference to
  `tails1154/rookcode-store`.

## 1.2.3 — 2026-12-16

### Changed

- Renamed the executable and product command to `rookcode`.
- Renamed the GitHub repository to `tails1154/rookcode`.
- Updated Linux, Windows, installer, release, and user-service names to match.

## 1.2.2 — 2026-12-16

### Added

- Added Web UI Discord channel configuration for bot token, application ID,
  server ID, and allowed channel IDs, with token redaction and local secret
  storage.
- New MCP entries default to Streamable HTTP URL configuration while retaining
  local stdio support.
- Fixed long chat titles overflowing the sidebar.

- Added Python-based plugin scaffolds with declared channel adapters.
- Added Channels and rookcode Store views to the Web UI, plus `rookcode
  store [--json]`.
- Created the public `tails1154/rookcode-store` catalog for plugins, Skills,
  and channel packages, with raw GitHub and API fallback loading.
- Added reviewed Store installation from both the CLI and Web UI.

- Added `setup.sh`, which installs the latest GitHub release to
  `/usr/local/bin/rookcode` and prints the command for interactive setup, with a
  `--from-source` development fallback.
- Added tagged-release automation for Linux release binaries.
- The installer now stops after installation and tells users to run
  `rookcode setup` explicitly.
- Windows setup service installation now creates and starts a per-user Task
  Scheduler task at logon.
- Added a preinstalled, non-overwriting `plugin-authoring` Skill to new
  workspaces so agents can design, test, and review rookcode plugins.
- Added `rookcode update`, which checks GitHub releases and installs a newer
  matching platform binary when available.
- Simplified the Web UI sidebar by removing export/import controls from the
  chat area.
- Streamed the current settings over the WebSocket so connected UIs reflect the
  server configuration.
- Started and reported the Codex app-server automatically when a Codex turn is
  requested.
- Removed the redundant global-install prompt from `rookcode setup`; the
  installer owns binary installation.
- Removed completed-turn loaders from the Web UI instead of leaving empty
  status rows.
- Added the Windows PowerShell installer and documented it in the README.

- Added a browser profile card for the user's preferred name, detail level, and
  timezone. It persists locally in `USER.md` and is available from Memory.
- Added browser controls for starting, restarting, and stopping the installed
  rookcode user service from Settings.
- Added per-session browser draft recovery so unsent chat text survives a
  refresh and clears after submission.
- Added a visible Reconnect control when the browser WebSocket goes offline.
- Added Copy actions to rendered user and agent messages.
- Added a one-click Discard draft control for restored chat drafts.
- Improved Markdown rendering for ordered and unordered lists.
- Added Web UI settings backup/import for provider, model, security, and MCP
  configuration without exporting secrets or runtime state.
- Improved the browser composer with newline-first input, Ctrl/Cmd+Enter to
  send, and a keyboard-shortcuts dialog available from the `?` button.

### Changed

- Persistent process output now forwards partial chunks immediately instead of
  waiting for a newline, keeping progress and interactive programs responsive.

### Fixed

- Updated all parameterized web API routes to Axum’s current `{name}` capture
  syntax so release builds start successfully instead of panicking at router
  construction.
- Added a router-construction regression test covering the full web API route
  table.
- Bootstrap now becomes complete only after a successful Web or TUI intro;
  interrupted introductions remain retryable, and completed bootstrap files are
  finalized with a durable marker.

### Added

- Local executable Plugins with `plugin.toml` manifests, declared JSON-line
  tools, CLI/API install/list/remove operations, browser management, and
  automatic tool registration for llama-server and Codex app-server. Plugin
  calls have a two-minute timeout and a 1 MiB output cap.
- Plugins can now be enabled or disabled without uninstalling them; relative
  plugin commands are also prevented from escaping their installed bundle.
- Added atomic local plugin updates through the CLI and `/api/plugins/update`,
  preserving the existing bundle if the replacement cannot be installed.
- Added direct plugin tool testing through the CLI and `/api/plugins/test`,
  with explicit JSON arguments and untrusted-result labeling.
- Added a browser “Test tool” action to installed plugin cards.
- Added bounded plugin execution audit logs (`rookcode plugins logs` and
  `GET /api/plugins/logs`) that omit arguments and output contents.
- Added a refreshable execution-audit panel to the browser Plugins view.
- Installed plugin cards now include a browser “Update” action backed by the
  local plugin replacement endpoint.
- Health and diagnostics now expose installed, enabled, and disabled plugin
  counts for monitoring.
- Plugin audit storage now rotates on write and retains only the latest 500
  entries.
- `rookcode doctor` now reports local-binary presence and read-only user-service
  installed, active, and enabled state, including in `--json` output.
- Added `rookcode service status --json` for script-friendly service checks,
  including when the unit is not installed.
- Added a live Settings system-status card with refresh and copy-to-JSON,
  backed by diagnostics fields for service, binary, provider, and processes.
- Chat uploads now accept drag-and-drop and clipboard-pasted files while
  retaining progress, cancellation, and existing size limits.
- `rookcode update --local` now restarts the installed user web service after
  a successful binary update.
- Local binary updates now stage and atomically swap the executable, avoiding a
  partially written target if copying is interrupted.
- Local updates now repoint an existing user service unit to the updated local
  binary before daemon-reloading and restarting it.
- Added `rookcode service start|stop|restart|status` for explicit user-service
  lifecycle management.
- Browser chat with WebSocket streaming, Markdown rendering, reasoning and
  tool activity, loaders, multiline input, file uploads, and agent-name labels.
- Interrupted WebSocket turns are checkpointed into the current session instead
  of disappearing when the connection closes mid-stream.
- Added a browser Stop control for intentionally cancelling an active stream;
  the existing bounded reconnect logic does not fight an intentional stop.
- Escape now invokes the same cancellation path while a stream is active.
- Guided arrow-key setup for llama-server and Codex app-server providers,
  model discovery, permission profiles, Exa configuration, provider testing,
  global installation, and service installation.
- Codex app-server bridging with rookcode-owned workspace, shell, process,
  memory, web, and MCP tools.
- Dedicated file, shell, persistent-process, memory, Context.dev, Exa, and
  MCP integrations with untrusted-output boundaries.
- Saved chat sessions with generated titles, search, rename, pinning, trash,
  Markdown/JSON export, and JSON import.
- Browser Memory and Processes views, including durable notes, chat/memory
  search, process stdin, output polling, and termination.
- Health, capabilities, redacted diagnostics, memory, and process APIs.
- MCP server testing from Settings with tool-discovery feedback before saving.
- Bounded browser WebSocket reconnects and keyboard navigation shortcuts.
- Browser Skills view with manifest previews and non-overwriting local installs.
- Skills now support staged update and trash-backed removal through the CLI and
  browser view.
- Added `rookcode plugins init` to generate a valid, non-overwriting plugin
  scaffold with a manifest and executable JSON-line example.
- Added a browser Create starter plugin form backed by `/api/plugins/init`.
- Plugin removal and replacement cleanup now use the operating-system trash
  instead of recursive deletion.
- Read-only workspace Files view with bounded previews and workspace path
  enforcement.
- Dedicated browser file write and trash actions, still guarded by the
  workspace boundary and operating-system trash policy.
- File editor optimistic revision checks to prevent stale browser edits from
  overwriting newer changes.
- Live Capabilities view showing the actual registered tool and feature surface.
- `rookcode doctor --json` for redacted machine-readable diagnostics.
- Browser Shell view using the same policy and workspace-CWD enforcement as the
  agent shell tool.
- Browser Processes view can now start interactive commands through the same
  policy and workspace-CWD enforcement, then send stdin or terminate them.
- Process cards now show command, working directory, and live/exited state.
- Removing an exited process is now safe and idempotent.
- Process output now retains a bounded 64 KiB tail for reliable browser refreshes.
- Browser Shell now offers bounded local command history with suggestions and
  keyboard recall.
- Added a Clear exited action for cleaning completed interactive processes in
  one step without affecting running children.
- Process output panels now include a Copy output action.
- The browser Files view can now download the currently open file.
- Upload destinations now use millisecond timestamps and collision-safe suffixes
  so same-named files are never silently overwritten.
- Sessions now record and display their last-updated time, with compatibility
  defaults for older session files.
- Added shared HTTP connection and overall request timeouts for model, web, Exa,
  Context.dev, and MCP-related requests.
- Workspace bootstrap files, identity handling, skills installation, update
  and uninstall commands, GitHub templates, CI, and project documentation.

### Security

- Standard, Hardened, and Allow All permission profiles.
- Recursive forced deletion is redirected to the operating-system trash,
  including under Allow All.
- Workspace file operations reject symlink escapes unless the selected policy
  explicitly allows arbitrary paths.
- Provider-native Codex tools remain disabled so rookcode controls execution.
- Multipart uploads enforce a 100 MiB aggregate request cap in addition to the
  20 MiB per-file limit.
- Browser uploads now show percentage progress while transferring.
- Active browser uploads can now be cancelled from the attachment control.
- One-shot shell execution now has a two-minute timeout and points timed-out
  work toward persistent process tools.

### Maintenance

- Run `make verify` before publishing a change; it formats, checks, tests, and
  builds the release binary.
