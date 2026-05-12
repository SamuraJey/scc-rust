# Deep Interview Spec: Rust Rewrite

## Metadata

- Profile: standard
- Context type: brownfield
- Rounds: 6
- Final ambiguity: 13%
- Threshold: 20%
- Context snapshot: `.omx/context/rust-rewrite-20260511T085736Z.md`
- Transcript: `.omx/interviews/rust-rewrite-20260511T085736Z.md`

## Clarity Breakdown

| Dimension | Clarity | Notes |
| --- | ---: | --- |
| Intent | 0.95 | User explicitly wants a Rust rewrite, not merely optimization. |
| Outcome | 0.90 | A Rust CLI binary that can replace current `scc` for users and runs faster/more efficiently. |
| Scope | 0.90 | Main CLI compatibility is in scope; MCP, badges, packaging, and release infrastructure are out. |
| Constraints | 0.85 | External behavior must match; internal design is unconstrained. |
| Success Criteria | 0.75 | Performance should be maximized and measured, but no fixed speedup threshold exists. |
| Context | 0.80 | Existing Go project and benchmark/test surfaces identified. Deeper architecture planning remains for `$ralplan`. |

## Intent

Rewrite the existing Go `scc` project to Rust as a first-class Rust port. The rewrite is not optional and should not be replaced by Go-only optimization. The Rust version should be faster and more memory/CPU efficient where practical.

## Desired Outcome

Deliver a Rust implementation of the main `scc` CLI that can serve as a drop-in replacement for the current Go CLI binary. A user should be able to swap the binary and see the same external CLI behavior, apart from improved speed/efficiency.

## In Scope

- Rust implementation of the main `scc` CLI.
- Compatibility with existing CLI flags and normal CLI workflows.
- Compatibility with CLI output formats used by the current CLI, including stdout/stderr behavior where applicable.
- Compatibility with CLI exit codes.
- Compatibility with CLI error output to the extent it is user-facing and not Go-runtime-specific.
- Language detection/counting behavior parity against existing fixtures and regression tests.
- Reuse or recreation of benchmark coverage that compares the Rust binary against the current Go baseline.
- Internal redesign in Rust, including new architecture, algorithms, data structures, concurrency model, parser layout, and crates.

## Out Of Scope / Non-Goals

- MCP server mode for the first stage.
- Badges tool/subcommand or separate badge utility behavior for the first stage.
- Packaging and binary publication.
- Release infrastructure such as Docker, Chocolatey, AUR, Homebrew, Snap, Scoop, WinGet, and related distribution scripts.
- Exact byte-for-byte matching of implementation-specific stack traces or Rust panic internals.
- Go-only optimization as a substitute for the Rust rewrite.

## Decision Boundaries

The implementation agent may decide without further confirmation:

- Rust crate selection.
- Rust module and crate architecture.
- Internal algorithms, data structures, buffering, memory layout, and concurrency model.
- How to port or transform `languages.json`/language definitions.
- How to structure parity tests and benchmark harnesses.
- How to stage the internal migration as long as the first accepted deliverable is a Rust CLI replacement within the stated scope.

The implementation agent must ask before:

- Dropping or changing a visible CLI flag, output format, exit code, or normal CLI behavior.
- Expanding first-stage scope to MCP, badges, packaging, or release infrastructure.
- Introducing a non-Rust implementation path as the main deliverable.

## Constraints

- External CLI behavior is a hard compatibility gate.
- Speed improvements must not be achieved by breaking visible CLI compatibility.
- Performance has no fixed numeric threshold, but must be measured and reported.
- The first stage is a development/porting task, not a release/distribution task.

## Acceptance Criteria

- A Rust CLI binary can execute the same core user-facing `scc` commands as the Go CLI.
- Existing CLI flags and output formats in scope behave compatibly with the Go implementation.
- stdout/stderr and exit codes match the Go CLI for tested normal and error scenarios, except for implementation-specific runtime traces.
- Existing Go fixtures/examples are translated into parity tests or used as black-box comparison tests against the Go binary.
- Rust implementation passes its own unit/integration tests.
- A black-box parity suite compares Rust output against the current Go CLI for representative repositories/files and formats.
- A benchmark suite compares Rust against Go on representative workloads and reports runtime and, where practical, memory/CPU evidence.
- Final report lists any residual incompatibilities or unported CLI behaviors explicitly.

## Assumptions Exposed And Resolved

- Assumption: Rust is just one possible optimization route.
  - Resolution: Incorrect. Rust rewrite is the required direction.
- Assumption: Drop-in replacement might include every repository surface.
  - Resolution: First stage means main CLI compatibility only.
- Assumption: Performance can have a hard numeric target.
  - Resolution: No hard threshold; maximize and measure.
- Assumption: Internal behavior must mirror Go.
  - Resolution: Only external CLI behavior must match. Internal implementation is free.

## Pressure-Pass Finding

Round 4 revisited the conflict between strict compatibility and speed. The resolved rule is: external CLI compatibility wins over speed when they conflict. Internal implementation may change freely to seek performance, but visible CLI behavior must remain compatible.

## Brownfield Evidence Notes

- `go.mod` identifies the current project as `github.com/boyter/scc/v3` using Go `1.25.2`.
- README describes `scc` as a fast code counter similar to cloc, sloccount, and tokei.
- README states performance is a primary product goal.
- Main source touchpoints include `main.go`, `mcp.go`, `cmd/badges/main.go`, `processor/`, `languages.json`, and documentation/package files.
- Existing benchmark surface includes `benchmark.sh` using `hyperfine` with repos such as valkey, cpython, linux, and sourcegraph.
- Existing microbenchmarks and regression tests live mainly under `processor/*_test.go`, plus `main_test.go` and `cmd/badges/main_test.go`.

## Recommended Handoff

Recommended next mode: `$ralplan`

Invocation:

```text
$plan --consensus --direct .omx/specs/deep-interview-rust-rewrite.md
```

Why: requirements are clear enough to stop interviewing, but a Rust rewrite needs architecture, crate strategy, parity-test design, benchmark strategy, and staging before execution.

Other possible handoffs:

- `$performance-goal`: appropriate if the next phase should optimize benchmark outcomes with evaluator-style performance tracking.
- `$ralph`: appropriate after planning artifacts exist and a single persistent execution loop should implement/verify.
- `$team`: appropriate if the rewrite is split into coordinated lanes such as CLI, language detection, counters, formatters, and benchmark/parity infrastructure.

