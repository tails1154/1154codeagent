#!/usr/bin/env bash
set -Eeuo pipefail

repo="${CODEAGENT1154_REPO:-tails1154/1154codeagent}"
install_path="/usr/local/bin/1154codeagent"
from_source=false

for arg in "$@"; do
    if [[ "$arg" == "--from-source" ]]; then
        from_source=true
    else
        printf 'Unknown installer option: %s\n' "$arg" >&2
        exit 2
    fi
done

temp_dir="$(mktemp -d)"
trap 'rm -rf "$temp_dir"' EXIT

if [[ "$from_source" == true ]]; then
    source_path="${BASH_SOURCE[0]:-}"
    [[ -n "$source_path" ]] || {
        printf '%s\n' '--from-source must be run from a source checkout, not piped from stdin' >&2
        exit 1
    }
    script_dir="$(cd -- "$(dirname -- "$source_path")" && pwd)"
    command -v cargo >/dev/null 2>&1 || {
        printf 'cargo is required for --from-source\n' >&2
        exit 1
    }
    printf 'Building 1154codeagent from %s...\n' "$script_dir"
    cargo build --release --manifest-path "$script_dir/Cargo.toml"
    binary="$script_dir/target/release/1154codeagent"
else
    case "$(uname -s):$(uname -m)" in
        Linux:x86_64|Linux:amd64) asset="1154codeagent-linux-x86_64" ;;
        Linux:aarch64|Linux:arm64) asset="1154codeagent-linux-aarch64" ;;
        *)
            printf 'No published 1154codeagent binary for %s/%s. Re-run with --from-source.\n' \
                "$(uname -s)" "$(uname -m)" >&2
            exit 1
            ;;
    esac

    command -v curl >/dev/null 2>&1 || {
        printf 'curl is required to download the latest 1154codeagent release\n' >&2
        exit 1
    }
    api_url="https://api.github.com/repos/${repo}/releases/latest"
    download_url="$(curl -fsSL "$api_url" | sed -n 's/.*"browser_download_url": "\(.*\)".*/\1/p' | { grep "/${asset}$" || true; } | head -n 1)"
    if [[ -z "$download_url" ]]; then
        printf 'The latest release has no %s asset. Re-run with --from-source.\n' "$asset" >&2
        exit 1
    fi
    binary="$temp_dir/1154codeagent"
    printf 'Downloading the latest 1154codeagent release for %s...\n' "$asset"
    curl -fsSL "$download_url" -o "$binary"
    chmod +x "$binary"
fi

[[ -x "$binary" ]] || {
    printf '1154codeagent binary was not produced at %s\n' "$binary" >&2
    exit 1
}

if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    install -Dm755 "$binary" "$install_path"
elif command -v sudo >/dev/null 2>&1; then
    sudo install -Dm755 "$binary" "$install_path"
elif command -v pkexec >/dev/null 2>&1; then
    pkexec install -Dm755 "$binary" "$install_path"
else
    printf 'Install requires sudo or pkexec to write %s\n' "$install_path" >&2
    exit 1
fi

printf 'Installed %s\n' "$install_path"
printf '%s\n' 'Run the interactive setup with:'
printf '%s\n' '  1154codeagent setup'
