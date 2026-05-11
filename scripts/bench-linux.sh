#!/usr/bin/env bash
set -euo pipefail
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo"
mkdir -p scc-rust/benchmarks/results
go build -ldflags="-s -w" -o ./scc
cargo build --manifest-path scc-rust/Cargo.toml --release
rust=./scc-rust/target/release/scc
if ! command -v hyperfine >/dev/null; then echo "hyperfine missing; benchmark skipped" | tee scc-rust/benchmarks/results/bench-linux.txt; exit 0; fi
target="${1:-linux}"
hyperfine --export-json scc-rust/benchmarks/results/linux-default.json './scc '"$target" "$rust ""$target" | tee scc-rust/benchmarks/results/linux-default.txt
