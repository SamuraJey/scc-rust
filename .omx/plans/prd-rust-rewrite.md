# PRD: Rust CLI Rewrite For scc

Status: consensus-approved planning artifact
Created: 2026-05-11T09:23:26Z
Source spec: `.omx/specs/deep-interview-rust-rewrite.md`
Companion test spec: `.omx/plans/test-spec-rust-rewrite.md`
Phase 0 ledger: `.omx/plans/rust-cli-compat-ledger.md`

## Requirements Summary

Build a Rust implementation of the main `scc` CLI as a stage-one drop-in replacement for the existing Go CLI. All Rust project code must live under a new repository-root subdirectory, `scc-rust/`.

The stage-one deliverable is the main CLI only. MCP server implementation, badges tooling, packaging, binary publication, Docker, Chocolatey, AUR, Homebrew, Snap, Scoop, WinGet, and release infrastructure are out of scope.

External CLI compatibility is the hard gate: flags, shorthands, defaults, parser behavior, help/version output, completion behavior, stdout, stderr, output files, user-facing errors, exit codes, ordering, language/counting results, and formatter output must match the Go CLI unless an incompatibility is explicitly recorded and approved. Performance should be maximized and measured, with no hard numeric speedup threshold. The local `linux/` directory is the first primary benchmark target.

## RALPLAN-DR Summary

Principles:

- Stage one is a Go-compatible main CLI drop-in, not a broader Rust product rewrite.
- Compatibility is inventory-driven, not representative-sample-driven.
- Rust may diverge internally, but externally observable behavior must be locked by Go-oracle golden tests.
- `scc-rust/` is the only home for Rust project code.
- Known incompatibilities must be explicit, tested, and reported.

Decision drivers:

- External CLI behavior is the contract: stdout/stderr, errors, output files, exit codes, ordering, help, and completion behavior.
- First benchmark target is local `linux/`, about 2.0G, matching the existing Linux benchmark flow in `benchmark.sh`.
- MCP server implementation, badges, publication, packaging, and release infrastructure are out of scope.

Viable options:

- Compatibility shell first, Rust-native engine behind it.
  - Chosen. It gives a narrow observable contract while allowing Rust-native walk/count/format internals.
- Direct Rust CLI rewrite with clap-native behavior.
  - Rejected. Cobra-vs-clap differences would leak into help, parse errors, suggestions, shorthands, completion, and `@flags.txt`.
- Bind or wrap Go behavior during migration.
  - Rejected. It delays the Rust drop-in value and muddies benchmark evidence.

## Evidence Anchors

- `main.go` intercepts `--mcp` before Cobra at lines 55-60.
- `main.go` implements `@flags.txt` expansion at lines 63-78.
- `main.go` defines the root command and normal processor entry at lines 80-97.
- `main.go` defines the main CLI flags at lines 102-529.
- `main.go` implements `completion --shell` at lines 541-549.
- `main.go` handles parse errors and similar-flag suggestions at lines 552-557.
- `processor/processor.go` defaults no path to `.` and exits on missing paths at lines 643-659.
- `processor/processor.go` configures walker ignore behavior at lines 679-693.
- `processor/formatters.go` dispatches output formats at lines 795-821.
- `main_test.go` covers invalid options and `@flags.txt` behavior at lines 274-307.
- `main_test.go` covers flag suggestions and deterministic output at lines 536-577.
- `benchmark.sh` benchmarks Linux at lines 156-173.

## In Scope

- Create a standalone Rust project under `scc-rust/`.
- Implement the main `scc` CLI compatibility shell.
- Implement all in-scope main CLI flags and shorthands from `main.go`.
- Implement `@flags.txt` expansion.
- Implement `completion --shell` behavior for the current supported shells.
- Mirror user-facing parser behavior, errors, help/version output, stdout/stderr, output files, and exit codes.
- Implement language metadata loading/detection from `languages.json` or a generated Rust equivalent.
- Implement code counting, complexity, ULOC/dryness, duplicates, minified/generated detection, remap, `count-as`, COCOMO, and LOCOMO behavior needed by the main CLI.
- Implement path walking, ignore rules, hidden files, symlinks, include/exclude filters, binary handling, and deterministic ordering.
- Implement every current main CLI formatter dispatched by `processor/formatters.go`: `tabular`, `wide`, `json`, `json2`, `csv`, `csv-stream`, `cloc-yaml`, `cloc-yml`, `html`, `html-table`, `sql`, `sql-insert`, and `openmetrics`, including `--format-multi`.
- Build Go-vs-Rust parity tests and benchmark scripts under `scc-rust/`.
- Run first primary performance comparison against local `linux/`.

## Out Of Scope

- MCP server implementation.
- Badges tool/subcommand or separate badge utility behavior.
- Packaging, binary publication, and release automation.
- Docker, Chocolatey, AUR, Homebrew, Snap, Scoop, WinGet, and related distribution scripts.
- Exact byte-for-byte matching of Go-specific runtime stack traces.
- Go-only optimization as a substitute for the Rust rewrite.

## Special Scope Decision: `--mcp`

`--mcp` is visible in the current CLI help and is intercepted before Cobra in the Go binary. Stage one does not implement MCP server mode. The Rust CLI should mirror help visibility if practical, but invoking server mode is a documented stage-one residual incompatibility unless the user later expands scope.

The implementation must record the exact chosen behavior in `.omx/plans/rust-cli-compat-ledger.md`, including expected exit status, stdout, stderr, and message. Silent drift is not allowed.

## Implementation Plan

### Phase 0: Inventory And Go Oracle

Create and complete `.omx/plans/rust-cli-compat-ledger.md`.

For every `main.go` flag and command path, record:

- Long name, shorthand, default, value type, repeatability, and accepted value shape.
- Output stream and output file behavior.
- Exit status for success and failure.
- User-facing parse/error/help/version/completion behavior.
- Downstream processor behavior and relevant Go source/test anchor.
- Go oracle command and expected stdout/stderr/status/files.
- Rust parity command and current status.

Mandatory special rows: `--mcp`, `@flags.txt`, default path `.` behavior, missing path behavior, `completion --shell`, unknown flag suggestions, all output formats, `--format-multi`, ignore toggles, symlinks, remap, `count-as`, duplicates, ULOC/dryness, minified/generated, COCOMO, LOCOMO, and benchmark commands.

Acceptance for Phase 0: no main CLI flag or command path is unclassified, and every ledger row has a Go oracle command.

### Phase 1: Rust CLI Compatibility Shell

Likely files:

- `scc-rust/Cargo.toml`
- `scc-rust/Cargo.lock`
- `scc-rust/src/main.rs`
- `scc-rust/src/cli.rs`
- `scc-rust/src/config.rs`
- `scc-rust/src/error.rs`
- `scc-rust/src/exit.rs`
- `scc-rust/src/output.rs`
- `scc-rust/tests/parity_cli.rs`
- `scc-rust/scripts/parity.sh`

Build a Rust facade that intentionally emulates Cobra-visible behavior before invoking engine code. `clap` may be used, but default clap output must not be accepted blindly where Cobra compatibility requires custom behavior.

Must handle:

- `@flags.txt` expansion.
- Unknown flags and similar-flag suggestions.
- Invalid values, missing args, shorthand behavior, help/version output, and exit status.
- `completion --shell`.
- File output behavior through `--output` and `--format-multi`.
- Explicit `--mcp` stage-one residual behavior.

Acceptance for Phase 1: parser, help/version, completion, error, stream, file-output, and exit-code parity tests pass for all ledger rows that do not need the counting engine.

### Phase 2: Rust-Native Engine Behind Golden Tests

Likely files:

- `scc-rust/src/model.rs`
- `scc-rust/src/language/mod.rs`
- `scc-rust/src/language/model.rs`
- `scc-rust/src/language/load.rs`
- `scc-rust/src/language/detect.rs`
- `scc-rust/src/language/trie.rs`
- `scc-rust/src/walk.rs`
- `scc-rust/src/filter.rs`
- `scc-rust/src/count/mod.rs`
- `scc-rust/src/count/stats.rs`
- `scc-rust/src/count/comments.rs`
- `scc-rust/src/count/complexity.rs`
- `scc-rust/src/count/minified.rs`
- `scc-rust/src/count/duplicates.rs`
- `scc-rust/src/aggregate.rs`

Implement path handling, language detection, file walking, filtering, counting, aggregation, and deterministic ordering behind the CLI shell.

Compatibility gates:

- No-arg default path is `.`.
- Missing path prints the Go-compatible message and exits `1`.
- `.gitignore`, `.ignore`, `.sccignore`, `.gitmodules`, `--count-ignore`, `--no-ignore`, `--no-scc-ignore`, `--no-gitignore`, `--no-gitmodule`, hidden files, symlinks, binary files, large-file filters, include/exclude extensions, exclude filenames, regex `--not-match`, `count-as`, remap flags, generated/minified flags, duplicates, ULOC/dryness, COCOMO, and LOCOMO have black-box parity coverage.
- Parallel traversal and aggregation must produce stable output across repeated runs.

Acceptance for Phase 2: same file set, counts, ordering, diagnostics, and exit codes as Go for fixture trees, `examples/`, and selected `linux/` slices.

### Phase 3: Formatter Parity

Likely files:

- `scc-rust/src/format/mod.rs`
- `scc-rust/src/format/tabular.rs`
- `scc-rust/src/format/json.rs`
- `scc-rust/src/format/csv.rs`
- `scc-rust/src/format/yaml.rs`
- `scc-rust/src/format/html.rs`
- `scc-rust/src/format/sql.rs`
- `scc-rust/src/format/openmetrics.rs`
- `scc-rust/src/cocomo.rs`
- `scc-rust/src/locomo.rs`
- `scc-rust/tests/parity_formatters.rs`

Implement all current main CLI formats dispatched by `processor/formatters.go`, including `--format-multi`.

Acceptance for Phase 3: every dispatched format has Go-vs-Rust golden coverage for stdout and generated files, including headers, ordering, empty states, numeric precision, output file paths, and error paths. Normalize only fields that are inherently variable in both implementations and document every normalization.

### Phase 4: Benchmark And Report

Likely files:

- `scc-rust/scripts/bench-linux.sh`
- `scc-rust/benchmarks/README.md`
- `scc-rust/benchmarks/results/`

Benchmark Go and Rust on local `linux/` using the existing Linux benchmark flow as the reference. Do not mutate release-oriented `benchmark.sh` in stage one unless explicitly approved later.

Benchmark command shapes:

- `hyperfine './scc linux' './scc-rust/target/release/scc linux'`
- Repeat with `-c` / `--no-complexity`.
- Repeat with `--by-file`.
- Repeat with `--format json`.
- Repeat with duplicate/minified/generated modes when parity is available.

Capture:

- Hyperfine JSON and text summary.
- Rust and Go binary versions/commit.
- Build commands and profiles.
- CPU count, OS, machine context.
- Runtime mean/stddev and memory if available through `/usr/bin/time -v` or equivalent.

Acceptance for Phase 4: final report includes benchmark table, compatibility ledger status, residual incompatibility ledger, and exact verification commands.

## Acceptance Criteria

- Rust project code is confined to `scc-rust/`.
- A Rust CLI binary builds and can be run in place of the Go `scc` for the main CLI workflows.
- `.omx/plans/rust-cli-compat-ledger.md` is complete and current.
- Main CLI behavior matches Go for all in-scope commands, flags, shorthands, formats, parser errors, completion behavior, paths, ignore semantics, output streams, output files, and exit codes.
- `--mcp` is the only planned visible residual, documented as out-of-scope server behavior for stage one with explicit expected status/output.
- All formatter dispatch paths in `processor/formatters.go` are covered by Go-vs-Rust parity tests.
- Language/counting parity covers `languages.json`, `examples/`, key regression fixtures, and selected `linux/` slices.
- Parallel traversal output is stable across repeated runs.
- Full `linux/` benchmark runs and produces recorded Go-vs-Rust results.
- Final report lists all residual incompatibilities; unapproved residuals block completion.

## Risks And Mitigations

- Risk: Cobra-vs-clap behavior differs.
  - Mitigation: compatibility shell, custom parser/error shims, golden tests for help/errors/suggestions/completion.
- Risk: `ignore` crate semantics differ from `gocodewalker`.
  - Mitigation: lock ignore/path behavior with Go-oracle tests before performance tuning.
- Risk: formatter byte differences create noisy failures.
  - Mitigation: exact snapshots for stable fields; explicit normalization only for documented variable fields.
- Risk: parallelism changes ordering.
  - Mitigation: deterministic sort/aggregation gate before formatting and repeated-run tests.
- Risk: counting edge cases regress across many languages.
  - Mitigation: port `processor/workers*_test.go`, detector tests, language examples, and issue fixtures early.
- Risk: performance work breaks compatibility.
  - Mitigation: parity suite before and after every optimization pass.

## ADR

Decision: build a compatibility shell first, with a Rust-native engine hidden behind locked Go golden tests.

Drivers:

- Stage-one drop-in CLI behavior.
- Hard external behavior gate.
- Rust-only implementation direction.
- `scc-rust/` isolation requirement.
- Local `linux/` benchmark target.

Alternatives considered:

- Clap-native CLI behavior.
  - Rejected because parser/help/error drift would violate drop-in compatibility.
- Faithful Go-shaped port as the primary architecture.
  - Rejected as the long-term structure because it may preserve global-state and pipeline constraints, but retained as the behavioral map.
- Representative parity only.
  - Rejected because every `main.go` flag and formatter path is externally observable.
- Implement MCP now.
  - Rejected because MCP server mode is explicitly out of stage-one scope.
- Optimize Go instead.
  - Rejected because the requirement is a Rust rewrite.

Consequences:

- More upfront inventory and test work.
- Lower risk of late CLI incompatibilities.
- Better Rust optimization headroom after parity is locked.
- Go remains the behavioral oracle until Rust parity is accepted.

Follow-ups:

- After stage-one acceptance, decide whether Rust becomes the primary repo binary.
- Later plan MCP, badges, packaging, and release infrastructure if desired.
- After compatibility is locked, consider `$performance-goal` for sustained optimization against `linux/`.

## Available Agent Types Roster

- `explore`: repo-local lookup, symbol mapping, current behavior evidence.
- `planner`: sequencing and plan updates.
- `architect`: architecture and tradeoff review.
- `executor`: implementation/refactoring.
- `debugger`: root-cause analysis for parity failures.
- `test-engineer`: parity suite and benchmark design.
- `verifier`: completion evidence and acceptance validation.
- `code-reviewer`: compatibility and quality review.
- `dependency-expert`: Rust crate evaluation if a dependency choice becomes contested.

## Follow-Up Staffing Guidance

Ralph path:

- Use `$ralph .omx/plans/prd-rust-rewrite.md` when one persistent owner should implement sequentially.
- Mandatory first milestone: Phase 0 ledger and Go-oracle test matrix.
- Suggested lane sequence: compatibility ledger -> CLI shell -> path/ignore/language engine -> counting engine -> formatters/cost models -> parity harness -> Linux benchmark -> optimization.
- Suggested reasoning: high for parser/ignore/counting/formatter parity; medium for scaffolding and scripts.

Team path:

- Use `$team .omx/plans/prd-rust-rewrite.md` when parallel delivery is preferred.
- Suggested lanes:
  - `executor`: `scc-rust/src/main.rs`, `src/cli.rs`, `src/config.rs`, `src/error.rs`, `src/exit.rs`.
  - `executor`: language metadata, detection, trie, remap/count-as.
  - `executor`: walk/filter/ignore/path semantics.
  - `executor`: count engine, complexity, duplicates, minified/generated, ULOC/dryness.
  - `executor`: formatters, COCOMO, LOCOMO.
  - `test-engineer`: Go-vs-Rust parity harness, golden fixtures, completion tests, benchmark scripts.
  - `verifier` or `code-reviewer`: residual ledger and acceptance review.
- Team verification path: every lane proves its fixture subset first, then integration must pass full parity, deterministic-output tests, and `linux/` benchmark before shutdown.

Launch hints:

```text
$ralph .omx/plans/prd-rust-rewrite.md
$team .omx/plans/prd-rust-rewrite.md
$ultragoal .omx/plans/prd-rust-rewrite.md
$performance-goal .omx/plans/prd-rust-rewrite.md
```

Goal-mode suggestions:

- `$ultragoal`: best default for durable implementation tracking across inventory, shell, engine, formatters, and benchmark.
- `$performance-goal`: use after compatibility is locked if the next objective is optimizing Rust against the local `linux/` benchmark.
- `$ralph`: best if one persistent owner should implement and verify sequentially.
- `$team`: best if speed matters and lanes can proceed in parallel behind the shared golden-test contract.

## Consensus Changelog

- Applied Architect feedback by replacing representative parity with full CLI inventory.
- Added explicit `--mcp` stage-one residual behavior.
- Added completion behavior to the compatibility gate.
- Added Cobra-vs-clap parser/error compatibility gate.
- Required all formatter dispatch paths, deterministic ordering, ignore/path semantics, and residual incompatibility ledger.
- Applied Critic suggestions by naming `.omx/plans/rust-cli-compat-ledger.md`, expanding language/counting parity, adding runnable command shapes in the test spec, and clarifying `--mcp`.
