# Rust Rewrite Status

Updated: 2026-05-30

## Current state

- `scc-rust/` is a standalone Rust crate that builds the `scc` binary.
- The CLI accepts the visible main flags/shorthands from the Go `main.go`, including `@flags.txt`, help/version, completion routing, output files, LOCOMO/COCOMO options, and `--mcp`.
- `--mcp` now starts a stdio JSON-RPC MCP server with the Go-compatible `analyze` tool shape: `initialize`, `ping`, `tools/list`, `tools/call`, text-content analysis results, tool-result errors, COCOMO, optional LOCOMO, per-file output, include/exclude extension filters, duplicate suppression, min/generated exclusion, sorting, and limits.
- The native engine implements deterministic recursive walk, language detection, line/comment/code/complexity counting, filtering, duplicate/ULOC/dryness/min-gen behavior, COCOMO/LOCOMO estimates, and formatter dispatch for the supported format names.
- Benchmark and parity harnesses exist under `scripts/`.

## Verification evidence

- PASS: `cargo fmt --check`
- PASS: `cargo test`
- PASS: `cargo clippy --all-targets -- -D warnings`
- PASS: `cargo build --release`
- PASS: `go build -ldflags="-s -w" -o ./scc` in `../scc`
- PASS: focused Go oracle tests with `env GOCACHE=/tmp/scc-go-cache LC_ALL=C go test . ./cmd/badges ./processor ./scripts`
- PASS: `../scc/scc --languages` vs `./target/release/scc --languages` diff is empty
- PASS: MCP parity smoke against `../scc/scc --mcp` for `initialize`, `tools/list`, `tools/call analyze`, missing path tool error, COCOMO, LOCOMO, per-file results, and tool schema (server version intentionally remains the Rust package version)

## Known residuals / cautions

- Full `go test ./...` in `../scc` is polluted by stale nested `scc-rust/target/tmp/...` Go fixtures; use focused Go package tests or clean the sibling worktree before treating `./...` as authoritative.
- Completion output is still handwritten and not byte-for-byte Cobra completion output.
- Large-repository count/parser/ignore parity should continue to be checked against the Go oracle before claiming broad semantic equivalence beyond the covered tests.
- Some migrated `.omx/` planning artifacts describe earlier stage-one MCP exclusion decisions and are historical, not current implementation state.
