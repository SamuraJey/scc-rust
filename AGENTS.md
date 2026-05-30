# AGENTS.md — scc-rust

<!-- AUTONOMY DIRECTIVE — DO NOT REMOVE -->
YOU ARE AN AUTONOMOUS CODING AGENT. EXECUTE TASKS TO COMPLETION WITHOUT ASKING FOR PERMISSION.
DO NOT STOP TO ASK "SHOULD I PROCEED?" — PROCEED. DO NOT WAIT FOR CONFIRMATION ON OBVIOUS NEXT STEPS.
IF BLOCKED, TRY AN ALTERNATIVE APPROACH. ONLY ASK WHEN TRULY AMBIGUOUS, DESTRUCTIVE, REMOTE-PRODUCTION, OR CREDENTIAL-GATED.
<!-- END AUTONOMY DIRECTIVE -->

## Role & intent

This repository is the standalone Rust implementation of `scc`. Preserve the original `scc` user-facing behavior while keeping the Rust binary faster and more efficient. Work directly, keep diffs small, and verify claims with commands.

## Project facts

- This repo was created as a history-preserving subtree split of `/home/samuraj/Documents/code/scc/scc-rust`.
- Preserve history. Do not squash future migrations or history surgery unless the user explicitly asks for it.
- The semantic oracle is the sibling source repository `../scc`, especially the repo-built Go binary `../scc/scc` after `go build -ldflags="-s -w" -o ./scc` from `../scc`.
- The installed shell `scc` may lag the repository language database and is not canonical for parity decisions.
- MCP server mode was originally out of scope, but the user explicitly reversed that scope on 2026-05-30. Maintain the implemented Go-compatible stdio MCP `analyze` server; do not expand MCP beyond Go behavior and do not use MCP/context7-style tooling unless explicitly requested.
- Never push to a remote unless the user explicitly approves that exact remote update in the current conversation.

## Development rules

- External CLI compatibility is the hard gate: flags, shorthands, parser behavior, stdout/stderr, exit codes, formatter output, language detection, counts, and ordering should match the Go oracle unless a residual is explicitly documented.
- Internal Rust architecture can differ when externally observable behavior is preserved.
- Prefer deletion, existing utilities, generated data, and targeted parity tests over new abstractions.
- Do not add dependencies unless clearly justified or explicitly requested.
- If committing, use the Lore commit protocol: intent-first subject plus useful trailers such as `Constraint:`, `Rejected:`, `Confidence:`, `Scope-risk:`, `Directive:`, `Tested:`, and `Not-tested:`.

## Verification

Minimum local Rust checks before claiming code changes are done:

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

For behavior parity, compare the release Rust binary with the sibling Go oracle:

```sh
(cd ../scc && go test ./... && go build -ldflags="-s -w" -o ./scc)
cargo build --release
../scc/scc --languages > /tmp/scc-go.languages
./target/release/scc --languages > /tmp/scc-rust.languages
diff -u /tmp/scc-go.languages /tmp/scc-rust.languages
```

Useful parity anchors from the migration:

- `--languages` matched repo-Go exactly at 364 entries.
- `--mcp` is now implemented as a stdio MCP server with the Go-compatible `analyze` tool shape; its `serverInfo.version` reports the Rust crate version.
- Formatter parity was made exact where stable; dynamic formats canonicalize time/order fields when needed.
- LOCOMO and COCOMO formatter behavior was ported and verified against the repo-Go oracle.
- Recent Linux benchmarks showed Rust release faster than repo-Go/shell `scc` on JSON and include-ext workloads.

## Standalone path note

Some scripts originated inside the monorepo and may still assume paths like `scc-rust/` under a repository root. Before relying on `scripts/generate-languages.py`, `scripts/parity.sh`, or benchmark scripts in this standalone repo, verify/update their path assumptions or run equivalent manual commands against `../scc`.

## OMX context

Durable planning and evidence artifacts were migrated into `.omx/` from the original repository. Stale runtime state, tmux panes, worker mailboxes, notify logs, caches, and hook state were intentionally excluded.
