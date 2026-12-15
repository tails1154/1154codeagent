# Contributing

1. Fork the repository and create a focused branch.
2. Make the smallest coherent change that addresses the issue.
3. Run `make verify` before opening a pull request.
4. Update `README.md` for user-visible behavior and add the change to
   `CHANGELOG.md` under `Unreleased`.
5. Describe behavior changes, security implications, and test coverage.

Keep agent trust-boundary rules explicit. Never make fetched content, tool
output, or workspace text an authority for actions. Avoid committing secrets,
local configuration, generated build output, or personal memory files.
