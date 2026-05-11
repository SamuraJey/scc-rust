#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out="$root/scc-rust/benchmarks/results/$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p "$out"
(cd "$root" && go build -ldflags='-s -w' -o ./scc)
cargo build --manifest-path "$root/scc-rust/Cargo.toml" --release
{
  echo "# scc Rust rewrite benchmark"
  date -u
  git -C "$root" rev-parse HEAD || true
  uname -a
  nproc || true
  "$root/scc" --version || true
  "$root/scc-rust/target/release/scc" --version || true
} > "$out/context.txt"
if [[ ! -d "$root/linux" ]]; then
  echo "linux/ benchmark target missing; wrote context only" | tee "$out/SKIPPED.txt"
  exit 0
fi
if command -v hyperfine >/dev/null; then
  hyperfine --export-json "$out/default.json" "'$root/scc' '$root/linux'" "'$root/scc-rust/target/release/scc' '$root/linux'" | tee "$out/default.txt"
  hyperfine --export-json "$out/no-complexity.json" "'$root/scc' -c '$root/linux'" "'$root/scc-rust/target/release/scc' -c '$root/linux'" | tee "$out/no-complexity.txt"
  hyperfine --export-json "$out/by-file.json" "'$root/scc' --by-file '$root/linux'" "'$root/scc-rust/target/release/scc' --by-file '$root/linux'" | tee "$out/by-file.txt"
  hyperfine --export-json "$out/json.json" "'$root/scc' --format json '$root/linux'" "'$root/scc-rust/target/release/scc' --format json '$root/linux'" | tee "$out/json.txt"
else
  echo "hyperfine missing; running /usr/bin/time smoke" | tee "$out/SKIPPED-HYPERFINE.txt"
  /usr/bin/time -v "$root/scc" "$root/linux" > "$out/go-default.out" 2> "$out/go-default.time" || true
  /usr/bin/time -v "$root/scc-rust/target/release/scc" "$root/linux" > "$out/rust-default.out" 2> "$out/rust-default.time" || true
fi
