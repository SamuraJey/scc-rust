#!/usr/bin/env bash
set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"
mkdir -p scc-rust/benchmarks/results
go build -ldflags="-s -w" -o ./scc
cargo build --manifest-path scc-rust/Cargo.toml --release
original_scc="${ORIGINAL_SCC:-./scc}"
rust_scc="${RUST_SCC:-./scc-rust/target/release/scc}"
if [[ ! -d linux ]]; then
  echo "SKIP: linux/ benchmark target not present" | tee scc-rust/benchmarks/results/bench-linux.txt
  exit 0
fi
if command -v hyperfine >/dev/null 2>&1; then
  hyperfine --export-json scc-rust/benchmarks/results/default.json "$original_scc linux" "$rust_scc linux" | tee scc-rust/benchmarks/results/default.txt
  hyperfine --export-json scc-rust/benchmarks/results/no-complexity.json "$original_scc -c linux" "$rust_scc -c linux" | tee scc-rust/benchmarks/results/no-complexity.txt
  hyperfine --export-json scc-rust/benchmarks/results/by-file.json "$original_scc --by-file linux" "$rust_scc --by-file linux" | tee scc-rust/benchmarks/results/by-file.txt
  hyperfine --export-json scc-rust/benchmarks/results/json.json "$original_scc --format json linux" "$rust_scc --format json linux" | tee scc-rust/benchmarks/results/json.txt
else
  python3 - "$original_scc" "$rust_scc" <<'PY' | tee scc-rust/benchmarks/results/bench-linux.txt
import json
import statistics
import subprocess
import sys
import time
from pathlib import Path

original, rust = sys.argv[1], sys.argv[2]
cases = [
    ("default", ["linux"]),
    ("no-complexity", ["-c", "linux"]),
    ("by-file", ["--by-file", "linux"]),
    ("json", ["--format", "json", "linux"]),
]
results = []

def measure(command):
    started = time.perf_counter()
    proc = subprocess.run(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    elapsed = time.perf_counter() - started
    if proc.returncode:
        raise SystemExit(proc.stderr.decode(errors="replace"))
    return elapsed

for name, args in cases:
    row = {"case": name, "args": args, "tools": {}}
    for label, binary in (("original", original), ("rust", rust)):
        command = [binary, *args]
        measure(command)
        runs = [measure(command) for _ in range(3)]
        row["tools"][label] = {
            "command": command,
            "runs_s": runs,
            "median_s": statistics.median(runs),
        }
    row["rust_vs_original"] = (
        row["tools"]["rust"]["median_s"] / row["tools"]["original"]["median_s"]
    )
    results.append(row)

Path("scc-rust/benchmarks/results/fallback.json").write_text(
    json.dumps(results, indent=2), encoding="utf-8"
)
print("| case | original median | rust median | rust/original |")
print("| --- | ---: | ---: | ---: |")
for row in results:
    print(
        f"| {row['case']} | {row['tools']['original']['median_s']:.4f}s | "
        f"{row['tools']['rust']['median_s']:.4f}s | {row['rust_vs_original']:.2f}x |"
    )
PY
fi
