#!/usr/bin/env bash
set -euo pipefail
case_name="${1:---basic}"
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo"
go build -ldflags="-s -w" -o ./scc
cargo build --manifest-path scc-rust/Cargo.toml --release
rust=./scc-rust/target/release/scc
case "$case_name" in
  --case) case_name="${2:-basic}" ;;
esac
status=0
run_pair() { local name="$1"; shift; echo "== $name =="; ./scc "$@" > /tmp/scc-go.out 2>/tmp/scc-go.err || true; "$rust" "$@" > /tmp/scc-rust.out 2>/tmp/scc-rust.err || true; diff -u /tmp/scc-go.out /tmp/scc-rust.out || status=1; }
run_pair help --help
run_pair version --version || true
run_pair fixture --ci -f csv examples/language/go.go
exit "$status"
