# scc-rust benchmarks

Run `scc-rust/scripts/bench-linux.sh` from the repository root. Results are written to `scc-rust/benchmarks/results/<timestamp>/` with context, hyperfine output when available, and fallback `/usr/bin/time -v` evidence when hyperfine is unavailable.
