#!/usr/bin/env bash
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
RUST_BIN="$ROOT/scc-rust/target/release/scc"
GO_BIN="$ROOT/scc"
case "${1:-smoke}" in
  --case) CASE="${2:-smoke}" ;;
  *) CASE="${1:-smoke}" ;;
esac
cargo build --manifest-path "$ROOT/scc-rust/Cargo.toml" --release >/dev/null
if [[ ! -x "$GO_BIN" ]]; then
  go build -ldflags="-s -w" -o "$GO_BIN" "$ROOT"
fi
run_pair() {
  local name=$1; shift
  local tmp; tmp=$(mktemp -d)
  set +e
  "$GO_BIN" "$@" >"$tmp/go.out" 2>"$tmp/go.err"; local go_status=$?
  "$RUST_BIN" "$@" >"$tmp/rust.out" 2>"$tmp/rust.err"; local rust_status=$?
  set -e
  printf '%-24s go=%s rust=%s\n' "$name" "$go_status" "$rust_status"
}
case "$CASE" in
  smoke|ignore-paths)
    run_pair help --help
    run_pair version --version
    run_pair missing-path /tmp/scc-rust-definitely-missing
    run_pair unknown-flag --farmat
    ;;
  *) echo "unknown case: $CASE" >&2; exit 2 ;;
esac
