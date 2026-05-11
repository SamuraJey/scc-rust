# scc-rust benchmark evidence

Run `scc-rust/scripts/bench-linux.sh` from the repository root after parity gates pass. The script records Hyperfine JSON/text artifacts in `scc-rust/benchmarks/results/` when `linux/` and `hyperfine` are available; otherwise it writes an explicit SKIP reason.
