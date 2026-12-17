# Security policy

## Supported versions

Only the latest commit on the `main` branch is currently supported.

## Reporting a vulnerability

Do not open a public issue for a security vulnerability. Contact the repository
maintainer privately through the GitHub security advisory workflow or the
maintainer's verified GitHub contact. Include the affected commit, reproduction
steps, impact, and any suggested fix. Do not include secrets in a report.

1154codeagent executes commands by design. Run it only in a workspace and network
environment you trust. Tool output and fetched web content are untrusted input,
and recursive forced deletion is redirected to trash by the harness policy.
