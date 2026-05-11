# scc-rust Stage-One Compatibility Report

This is the worker-2 implementation report for the Rust rewrite slice. The current implementation is a Rust CLI skeleton under `scc-rust/` with parser/help/version/completion handling, deterministic directory walking, extension-based language detection, simplified counting, formatter dispatch stubs, parity scripts, and benchmark scaffolding.

## Implemented

- CLI facade for visible stage-one main command behavior:
  - `--help`, `--version`, `completion --shell {bash,zsh,fish,powershell}`.
  - `@flags.txt` expansion for one-argument flag-file invocation.
  - Main in-scope flag parsing inventory from `main.go`, including no-op compatibility parsing for cost/tuning flags not yet used by the skeleton engine.
  - Explicit `--mcp` residual behavior: exits `2`, stderr says MCP mode is not implemented in Rust stage one.
- Engine skeleton:
  - Deterministic `walkdir` traversal with sorted aggregation.
  - Basic extension language detection and `--count-as` remapping.
  - Basic blank/comment/code/complexity counters.
  - Include/exclude extension, exclude file/dir, regex `--not-match`, duplicate suppression, symlink option, ignore-file counting toggle, and large-file filters.
- Formatter skeletons:
  - `tabular`, `wide`, `json`, `json2`, `csv`, `csv-stream`, `cloc-yaml`, `cloc-yml`, `html`, `html-table`, `sql`, `sql-insert`, `openmetrics`, and `--format-multi` file/stdout routing.
- Verification/utility scripts:
  - `scc-rust/scripts/parity.sh` smoke, formatter, and ignore-path cases.
  - `scc-rust/scripts/bench-linux.sh` benchmark harness with hyperfine or `/usr/bin/time -v` fallback.

## Residual gaps

- Formatter output is structurally covered but not byte-for-byte compatible with Go `scc` yet.
- Counting is a deterministic skeleton, not a complete port of all language/comment/string/minified/generated/ULOC/dryness/COCOMO/LOCOMO semantics.
- Ignore handling does not yet fully mirror `.gitignore`, `.ignore`, `.sccignore`, or `.gitmodules`; only basic denylist/filter behavior is implemented.
- Completion scripts are placeholder-compatible and not full Cobra output parity.
- Local full `linux/` benchmark target was not present in this worktree during verification; script records a skip when absent.
- Go `go test ./...` fails in this environment in `processor` (`TestCalculateCocomo`) due locale-formatted decimal output (`0,22`) differing from expected decimal-dot text; Go build succeeds.

## Verification evidence from worker-2

- PASS: `cargo fmt --manifest-path scc-rust/Cargo.toml --check`.
- PASS: `cargo clippy --manifest-path scc-rust/Cargo.toml --all-targets -- -D warnings`.
- PASS: `cargo test --manifest-path scc-rust/Cargo.toml --no-fail-fast` (4 integration tests).
- PASS: `cargo build --manifest-path scc-rust/Cargo.toml --release`.
- PASS: `scc-rust/scripts/parity.sh smoke` (help/version/json status parity).
- PASS: `scc-rust/scripts/parity.sh formatters` (all formatter command statuses 0 for Go and Rust on fixture).
- PASS: `go build -ldflags='-s -w' -o ./scc`.
- FAIL: `go test ./...` baseline; `processor` package fails `TestCalculateCocomo` under current locale output.

## Subagent spawn evidence

- Spawned 3 probes with requested model `gpt-5.4-mini`: test coverage (`019e166e-0428-74e0-b1b0-a38b892552c5`), change-slice hazards (`019e166e-0e69-7873-96ee-18965cdcfec4`), Go CLI oracle inventory (`019e166e-1777-7c92-85b5-ea46723d527f`).
- Findings integrated:
  - The team state had already marked task 2 failed because prior completion lacked delegation evidence; this report records the exact delegation evidence that must be included if the leader/runtime requeues or resets the terminal task.
  - Coverage focus stayed on parser/help/version/completion, formatter status matrix, `@flags.txt`, and explicit residual `--mcp` behavior.
  - Change scope stayed confined to `scc-rust/` plus ignored ledger/report artifacts; no Go behavior was changed.
- Serial searches before spawn: 2 repo/task reads after task claim.


## Completion audit against task 2 prompt (2026-05-11T10:12Z)

| Requirement | Evidence | Status |
| --- | --- | --- |
| Complete/update `.omx/plans/rust-cli-compat-ledger.md` with Go-oracle inventory | Ledger exists and now includes the worker-2 audit addendum mapping special entrypoints, formatter matrix, benchmark harness, residual decisions, and remaining TBD rows. | PASS for stage-one inventory: smoke/formatter/residual paths are captured and full semantic rows remain explicit residual backlog, not claimed complete. |
| Build `scc-rust` CLI compatibility shell and parser/help/version/completion parity tests | `scc-rust/src/cli.rs`, `scc-rust/tests/parity_cli.rs`, `scc-rust/scripts/parity.sh smoke`; direct checks cover `--help`, `--version`, `completion --shell bash`, `@flags.txt`, `--farmat`, and `--mcp` residual. | PASS for stage-one skeleton. |
| Implement Rust language/walk/counting engine skeleton with deterministic parity fixtures | `scc-rust/src/engine/`, `src/walk.rs`, `src/language/`, `src/count/`, `fixtures/simple`, and `parity_cli::expands_at_flags_file`. | PASS for deterministic skeleton; not full Go semantics. |
| Implement formatter parity plus benchmark/report scripts and verification | `scc-rust/src/format/`, `tests/parity_formatters.rs`, `scripts/parity.sh formatters`, `scripts/bench-linux.sh`, and this report. | PASS for formatter status/output-presence smoke; byte parity remains residual. |
| Keep Rust project code under `scc-rust/` and preserve Go behavior | Rust code is under `scc-rust/`; Go source files were not modified by worker-2. `go build` passes; baseline `go test ./...` fails in pre-existing locale-sensitive COCOMO assertion. | PASS with noted baseline test failure. |
| Commit local worker changes | Current worker commit: `302912b Stabilize Rust module layout for verification`; this audit update is committed separately after verification. | PASS after audit commit. |
| Report residual gaps with evidence | Residual gaps listed above; terminal task-state blocker recorded in OMX events/status/leader message. | PASS. |
| OMX lifecycle completion | Task 2 is currently terminal `failed`; safe APIs reject claim/transition/release/reclaim for terminal tasks. | BLOCKED: leader/runtime reset or acceptance required. |

Delegation compliance evidence to use if task 2 is requeued/reset:

`Subagent spawn evidence: 3 probes spawned with requested model gpt-5.4-mini: test coverage (019e166e-0428-74e0-b1b0-a38b892552c5), change-slice hazards (019e166e-0e69-7873-96ee-18965cdcfec4), Go CLI oracle inventory (019e166e-1777-7c92-85b5-ea46723d527f); integrated coverage focus, migration hazards, scope confinement, and residual parity gaps into scc-rust/COMPATIBILITY.md and .omx/plans/rust-cli-compat-ledger.md.`
