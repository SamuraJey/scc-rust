# Rust rewrite benchmarks

Run `scc-rust/scripts/bench-linux.sh` from the repository root. The script builds the Go oracle and Rust candidate, captures machine/version context, and writes hyperfine output under `scc-rust/benchmarks/results/` when `hyperfine` and the local `linux/` target are available.
