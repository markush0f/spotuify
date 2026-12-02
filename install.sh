#!/usr/bin/env bash
set -euo pipefail

REPO="${SPOTUIFY_REPO:-markush0f/spotuify}"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${SPOTUIFY_VERSION:-latest}"

need_cmd() {
  command -v "$1" >/dev/null 2>&1
}

download() {
  local url="$1"
  local dest="$2"
  if need_cmd curl; then
    curl -fsSL "$url" -o "$dest"
  elif need_cmd wget; then
    wget -qO "$dest" "$url"
  else
    echo "Error: curl or wget is required to download Spotuify." >&2
    return 1
  fi
}

install_from_release() {
  local os arch asset base_url tmp_dir
  os="$(uname -s)"
  if [[ "$os" != "Linux" ]]; then
    echo "Prebuilt binaries are currently published for Linux (detected: $os)." >&2
    return 1
  fi

  case "$(uname -m)" in
    x86_64|amd64) arch="x86_64" ;;
    aarch64|arm64) arch="aarch64" ;;
    *)
      echo "Unsupported architecture: $(uname -m)" >&2
      return 1
      ;;
  esac

  asset="spotuify-linux-${arch}.tar.gz"
  if [[ "$VERSION" == "latest" ]]; then
    base_url="https://github.com/${REPO}/releases/latest/download"
  else
    base_url="https://github.com/${REPO}/releases/download/${VERSION}"
  fi

  tmp_dir="$(mktemp -d)"
  trap 'rm -rf "$tmp_dir"' EXIT

  echo "Downloading ${asset} (${VERSION})..."
  if ! download "${base_url}/${asset}" "${tmp_dir}/${asset}"; then
    return 1
  fi

  if need_cmd sha256sum && download "${base_url}/SHA256SUMS.txt" "${tmp_dir}/SHA256SUMS.txt" 2>/dev/null; then
    (cd "$tmp_dir" && grep " ${asset}$" SHA256SUMS.txt | sha256sum -c - >/dev/null)
  fi

  tar -xzf "${tmp_dir}/${asset}" -C "$tmp_dir"
  mkdir -p "$INSTALL_DIR"
  install -m 755 "${tmp_dir}/spotuify" "${INSTALL_DIR}/spotuify"
  ln -sf spotuify "${INSTALL_DIR}/spty"
}

install_from_source() {
  local script_dir=""
  if [[ -n "${BASH_SOURCE[0]:-}" && -f "${BASH_SOURCE[0]}" ]]; then
    script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  fi
  if [[ -z "$script_dir" || ! -f "$script_dir/Cargo.toml" ]]; then
    echo "Error: could not download a prebuilt release binary and no local Cargo.toml was found." >&2
    echo "Check releases at https://github.com/${REPO}/releases" >&2
    exit 1
  fi
  if ! need_cmd cargo; then
    echo "Error: no prebuilt release found and cargo is not installed." >&2
    echo "Check releases at https://github.com/${REPO}/releases or install Rust: https://rustup.rs" >&2
    exit 1
  fi

  echo "Building Spotuify from source..."
  cargo build --profile dist --locked --manifest-path "$script_dir/Cargo.toml"
  mkdir -p "$INSTALL_DIR"
  install -m 755 "$script_dir/target/dist/spotuify" "$INSTALL_DIR/spotuify"
  ln -sf spotuify "$INSTALL_DIR/spty"
}

if [[ "${SPOTUIFY_FROM_SOURCE:-0}" == "1" ]]; then
  install_from_source
elif ! install_from_release; then
  install_from_source
fi

echo "Installed: $INSTALL_DIR/spotuify (alias: spty)"

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    echo "Warning: $INSTALL_DIR is not in PATH. Add to your shell profile:"
    echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
    ;;
esac
