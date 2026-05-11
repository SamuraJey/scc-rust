#!/usr/bin/env bash
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
OUT="$ROOT/scc-rust/benchmarks/results/$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p "$OUT"
go build -ldflags="-s -w" -o "$ROOT/scc" "$ROOT"
cargo build --manifest-path "$ROOT/scc-rust/Cargo.toml" --release
{
  echo "# scc Rust rewrite benchmark"
  date -u
  uname -a
  "$ROOT/scc" --version || true
  "$ROOT/scc-rust/target/release/scc" --version || true
} > "$OUT/context.txt"
if command -v hyperfine >/dev/null && [[ -d "$ROOT/linux" ]]; then
  hyperfine --export-json "$OUT/linux-default.json" "$ROOT/scc $ROOT/linux" "$ROOT/scc-rust/target/release/scc $ROOT/linux" | tee "$OUT/linux-default.txt"
else
  echo "hyperfine or linux/ benchmark target unavailable; context captured only" | tee "$OUT/README.txt"
fi
