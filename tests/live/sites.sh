#!/usr/bin/env bash
#
# Throwaway CKAN sites, one for each release in tests/releases.toml.
#
#   bash tests/live/sites.sh up      starts them, waits until each is healthy, and seeds them
#   bash tests/live/sites.sh down    removes their containers, volumes and tokens
#
# `up` exits with 0 only when every site is healthy and seeded, and you can safely run it again. The tokens it creates
# go to target/sites/, which git ignores. Everything belongs to the compose project ckan-client-sites, and no other
# container is touched.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
STATE="$ROOT/target/sites"

python() { python3 -B "$@"; }

compose() {
  python "$HERE/sites.py" "$STATE/releases.json"
  docker compose --file "$HERE/compose.yaml" --file "$STATE/releases.json" "$@"
}

case "${1:-}" in
  up)
    compose up --detach --wait --wait-timeout 600
    python "$HERE/seed.py"
    ;;
  down)
    compose down --volumes --remove-orphans
    rm -rf "$STATE"
    ;;
  *)
    echo "usage: sites.sh up | down" >&2
    exit 2
    ;;
esac
