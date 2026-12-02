#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if [[ -z "${VPS_TARGET:-}" && -f "$ROOT_DIR/.env" ]]; then
  set -a
  # shellcheck disable=SC1091
  source "$ROOT_DIR/.env"
  set +a
fi

if [[ -z "${VPS_TARGET:-}" ]]; then
  echo "Error: define VPS_TARGET (ej. user@mi-vps:/var/www/spotuify) en tu entorno o en .env" >&2
  exit 1
fi

HOST_PART="${VPS_TARGET%%:*}"
PATH_PART="${VPS_TARGET#*:}"
if [[ "$HOST_PART" == "$VPS_TARGET" || -z "$PATH_PART" ]]; then
  echo "Error: VPS_TARGET debe tener formato user@host:/ruta/destino (actual: $VPS_TARGET)" >&2
  exit 1
fi

SSH_OPTS="ssh -o BatchMode=yes"
if [[ -n "${VPS_SSH_PORT:-}" ]]; then
  SSH_OPTS="$SSH_OPTS -p ${VPS_SSH_PORT}"
fi

echo "Building landing..."
(cd "$ROOT_DIR/landing" && ASTRO_TELEMETRY_DISABLED=1 bun run build)

echo "Deploying landing/dist/ -> ${VPS_TARGET}..."
$SSH_OPTS "$HOST_PART" "mkdir -p '${PATH_PART}'"
rsync -az --delete -e "$SSH_OPTS" "$ROOT_DIR/landing/dist/" "${VPS_TARGET%/}/"
echo "Landing deployed."
