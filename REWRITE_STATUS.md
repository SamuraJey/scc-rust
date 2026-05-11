# Rust Rewrite Status

Updated: 2026-05-11T09:55Z
Worker: worker-3

## Current state

- `scc-rust/` contains a standalone Rust crate that builds the `scc` binary.
- The compatibility shell accepts the visible main CLI flags/shorthands from `main.go`, implements `@flags.txt` expansion, help/version smoke behavior, known unknown-flag suggestions, completion command routing, output files, and the documented `--mcp` stage-one residual.
- The native engine is still a skeleton: deterministic recursive walk, minimal language detection, simple line/comment/code/complexity counters, and formatter dispatch for all PRD-required format names.
- Benchmark and parity harnesses exist under `scc-rust/scripts/`.

## Verification evidence

- PASS: `cargo fmt --manifest-path scc-rust/Cargo.toml --check`
- PASS: `cargo clippy --manifest-path scc-rust/Cargo.toml --all-targets -- -D warnings`
- PASS: `cargo test --manifest-path scc-rust/Cargo.toml` (5 Rust tests)
- PASS: `cargo build --manifest-path scc-rust/Cargo.toml --release`
- PASS: `scc-rust/scripts/parity.sh smoke` returned matching Go/Rust statuses for help, version, missing path, and unknown flag smoke cases.
- FAIL: `go test ./...` fails in the pre-existing Go `processor` package at `TestCalculateCocomo` in this environment; root and `cmd/badges` packages pass. No Go files were changed in this worker slice.

## Residual gaps

- Completion output is placeholder text, not byte-for-byte Cobra completion scripts.
- Full `languages.json` metadata is not loaded/generated yet.
- Ignore files, symlink policy, binary/large-file filtering, remap/count-as, generated/minified detection, duplicate filtering, ULOC/dryness, COCOMO, LOCOMO, and formatter byte parity remain incomplete.
- `--format-multi` is parser-accepted but not implemented.
- Full Go oracle stdout/stderr/file golden capture remains pending for most ledger rows.
