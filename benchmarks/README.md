# scc-rust Benchmarks

`scc-rust/scripts/bench-linux.sh` builds the Go oracle and Rust candidate, then runs the primary Linux hyperfine comparison when `hyperfine` and the local `linux/` target are available. Results are written under `scc-rust/benchmarks/results/`.
