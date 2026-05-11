#!/usr/bin/env bash
set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"
mkdir -p scc-rust/benchmarks/results
go build -ldflags="-s -w" -o ./scc
cargo build --manifest-path scc-rust/Cargo.toml --release
if [[ ! -d linux ]]; then
  echo "SKIP: linux/ benchmark target not present" | tee scc-rust/benchmarks/results/bench-linux.txt
  exit 0
fi
if command -v hyperfine >/dev/null 2>&1; then
  hyperfine --export-json scc-rust/benchmarks/results/default.json './scc linux' './scc-rust/target/release/scc linux' | tee scc-rust/benchmarks/results/default.txt
  hyperfine --export-json scc-rust/benchmarks/results/no-complexity.json './scc -c linux' './scc-rust/target/release/scc -c linux' | tee scc-rust/benchmarks/results/no-complexity.txt
  hyperfine --export-json scc-rust/benchmarks/results/by-file.json './scc --by-file linux' './scc-rust/target/release/scc --by-file linux' | tee scc-rust/benchmarks/results/by-file.txt
  hyperfine --export-json scc-rust/benchmarks/results/json.json './scc --format json linux' './scc-rust/target/release/scc --format json linux' | tee scc-rust/benchmarks/results/json.txt
else
  echo "SKIP: hyperfine not installed" | tee scc-rust/benchmarks/results/bench-linux.txt
fi
