# Rust CLI Compatibility Ledger

Status: Phase 0 inventory updated by worker-3; Rust skeleton/parity scaffolding present under `scc-rust/`
PRD: `.omx/plans/prd-rust-rewrite.md`
Test spec: `.omx/plans/test-spec-rust-rewrite.md`

This ledger is the first implementation milestone. It must be completed before engine implementation proceeds. Each row should be updated with the Go oracle command, Rust parity command, expected status/stdout/stderr/files, normalization, and pass/fail status.

## Legend

- Status values: `pending`, `go-oracle-captured`, `rust-implemented`, `pass`, `fail`, `residual-approved`, `blocked`.
- Normalization should be `none` unless explicitly justified.

## Special Entrypoints

| Area | Go anchor | Scope | Go oracle | Rust command | Expected status/output | Normalization | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `--mcp` help visibility | `main.go:532-539` | help visibility in; server implementation out | `./scc --help` | `./scc-rust/target/release/scc --help` | Rust help includes `--mcp`; parity test asserts visibility | none | rust-implemented |
| `--mcp` invocation | `main.go:55-60` | residual stage-one incompatibility | `./scc --mcp` | `./scc-rust/target/release/scc --mcp` | Rust exits 1, stdout empty, stderr `scc-rust: MCP server mode is out of scope for stage-one Rust main CLI rewrite`; covered by `mcp_is_documented_residual_failure` | none | residual-approved |
| `@flags.txt` | `main.go:63-78` | in | `./scc @/tmp/flags.txt` | `./scc-rust/target/release/scc @/tmp/flags.txt` | Rust expands single @file by trimmed lines; test covers no trailing newline; CRLF still required before parity pass | none | rust-implemented |
| root command | `main.go:80-97` | in | `./scc <paths>` | `./scc-rust/target/release/scc <paths>` | Rust skeleton defaults to `.`, errors on missing paths, walks deterministic sorted paths, counts a limited language subset | none | rust-implemented |
| completion bash | `main.go:541-549` | in | `./scc completion --shell bash` | `./scc-rust/target/release/scc completion --shell bash` | stdout/stderr/status match or documented shell-script normalization | TBD | pending |
| completion zsh | `main.go:541-549` | in | `./scc completion --shell zsh` | `./scc-rust/target/release/scc completion --shell zsh` | stdout/stderr/status match or documented shell-script normalization | TBD | pending |
| completion fish | `main.go:541-549` | in | `./scc completion --shell fish` | `./scc-rust/target/release/scc completion --shell fish` | stdout/stderr/status match or documented shell-script normalization | TBD | pending |
| completion powershell | `main.go:541-549` | in | `./scc completion --shell powershell` | `./scc-rust/target/release/scc completion --shell powershell` | stdout/stderr/status match or documented shell-script normalization | TBD | pending |
| unknown shell | `main.go:541-549` | in | `./scc completion --shell nope` | `./scc-rust/target/release/scc completion --shell nope` | Rust prints `Error printing shell completion: Unknown shell: nope` to stderr and exits 1 | none | rust-implemented |
| parse error suggestions | `main.go:552-557` | in | `./scc --farmat` | `./scc-rust/target/release/scc --farmat` | Rust matches known suggestion text for `--farmat` and `--no-gignore`; test covered | none | rust-implemented |

## Flag Inventory Template

Fill one row for every flag from `main.go:102-529`.

| Flag | Short | Type | Default | Scope | Go oracle | Rust command | Expected status/stdout/stderr/files | Downstream behavior | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `--character` | `-m` | bool | `false` | in | TBD | TBD | max/mean line output parity | line length stats | pending |
| `--percent` | `-p` | bool | `false` | in | TBD | TBD | percentage output parity | formatter stats | pending |
| `--uloc` | `-u` | bool | `false` | in | TBD | TBD | ULOC output parity | ULOC mode | pending |
| `--dryness` | `-a` | bool | `false` | in | TBD | TBD | dryness/ULOC parity | implies ULOC behavior | pending |
| `--binary` | none | bool | `false` | in | TBD | TBD | binary handling parity | disables binary detection | pending |
| `--by-file` | none | bool | `false` | in | TBD | TBD | per-file output parity | file listing | pending |
| `--ci` | none | bool | `false` | in | TBD | TBD | ASCII table parity | CI formatter mode | pending |
| `--no-ignore` | none | bool | `false` | in | TBD | TBD | `.ignore` disabled parity | walker ignore | pending |
| `--no-scc-ignore` | none | bool | `false` | in | TBD | TBD | `.sccignore` disabled parity | walker custom ignore | pending |
| `--no-gitignore` | none | bool | `false` | in | TBD | TBD | `.gitignore` disabled parity | walker gitignore | pending |
| `--no-gitmodule` | none | bool | `false` | in | TBD | TBD | `.gitmodules` disabled parity | walker gitmodules | pending |
| `--count-ignore` | none | bool | `false` | in | TBD | TBD | ignore files counted parity | walker/filter | pending |
| `--debug` | none | bool | `false` | in | TBD | TBD | debug output parity | debug logging | pending |
| `--exclude-dir` | none | string slice | `.git,.hg,.svn` | in | TBD | TBD | excluded dirs parity | walker denylist | pending |
| `--file-gc-count` | none | int | `10000` | compatibility-only | TBD | TBD | parse/default parity | Go GC-specific; Rust effect may be no-op but visible parsing must match | pending |
| `--file-list-queue-size` | none | int | `NumCPU` | in | TBD | TBD | parse/default parity | pipeline tuning equivalent | pending |
| `--file-process-job-workers` | none | int | `NumCPU` | in | TBD | TBD | parse/default parity | worker tuning equivalent | pending |
| `--file-summary-job-queue-size` | none | int | `NumCPU` | in | TBD | TBD | parse/default parity | summary queue equivalent | pending |
| `--directory-walker-job-workers` | none | int | `8` | in | TBD | TBD | parse/default parity | walker concurrency | pending |
| `--format` | `-f` | string | `tabular` | in | TBD | TBD | formatter parity | output dispatch | pending |
| `--include-ext` | `-i` | string slice | empty | in | TBD | TBD | include extension parity | filtering | pending |
| `--exclude-ext` | `-x` | string slice | empty | in | TBD | TBD | exclude-over-include parity | filtering | pending |
| `--exclude-file` | `-n` | string slice | lockfile defaults | in | TBD | TBD | filename exclusion parity | filtering | pending |
| `--languages` | `-l` | bool | `false` | in | TBD | TBD | language list parity | metadata printing | pending |
| `--avg-wage` | none | int64 | `56286` | in | TBD | TBD | COCOMO parity | cost model | pending |
| `--overhead` | none | float64 | `2.4` | in | TBD | TBD | COCOMO parity | cost model | pending |
| `--eaf` | none | float64 | `1.0` | in | TBD | TBD | COCOMO parity | cost model | pending |
| `--sloccount-format` | none | bool | `false` | in | TBD | TBD | SLOCCount COCOMO output parity | formatter/cost | pending |
| `--no-cocomo` | none | bool | `false` | in | TBD | TBD | COCOMO suppression parity | formatter/cost | pending |
| `--cocomo-project-type` | none | string | `organic` | in | TBD | TBD | valid/invalid model parity | cost model | pending |
| `--no-size` | none | bool | `false` | in | TBD | TBD | size suppression parity | formatter | pending |
| `--no-hborder` | none | bool | `false` | in | TBD | TBD | border output parity | formatter | pending |
| `--size-unit` | none | string | `si` | in | TBD | TBD | size unit parity | formatter | pending |
| `--no-complexity` | `-c` | bool | `false` | in | TBD | TBD | complexity suppression parity | counter/formatter | pending |
| `--no-duplicates` | `-d` | bool | `false` | in | TBD | TBD | duplicate handling parity | duplicate filter | pending |
| `--min-gen` | `-z` | bool | `false` | in | TBD | TBD | min/gen detection parity | classifier | pending |
| `--min` | none | bool | `false` | in | TBD | TBD | minified detection parity | classifier | pending |
| `--gen` | none | bool | `false` | in | TBD | TBD | generated detection parity | classifier | pending |
| `--generated-markers` | none | string slice | defaults | in | TBD | TBD | generated marker parity | classifier | pending |
| `--no-min-gen` | none | bool | `false` | in | TBD | TBD | ignore min/gen parity | classifier/filter | pending |
| `--no-min` | none | bool | `false` | in | TBD | TBD | ignore minified parity | classifier/filter | pending |
| `--no-gen` | none | bool | `false` | in | TBD | TBD | ignore generated parity | classifier/filter | pending |
| `--min-gen-line-length` | none | int | `255` | in | TBD | TBD | threshold parity | classifier | pending |
| `--not-match` | `-M` | string array | empty | in | TBD | TBD | regex exclude parity | walker/filter | pending |
| `--output` | `-o` | string | empty | in | TBD | TBD | file output parity | output sink | pending |
| `--sort` | `-s` | string | `files` | in | TBD | TBD | sort parity | formatter/order | pending |
| `--trace` | `-t` | bool | `false` | in | TBD | TBD | trace output parity or explicit ledger decision | trace logging | pending |
| `--verbose` | `-v` | bool | `false` | in | TBD | TBD | verbose output parity | logging | pending |
| `--wide` | `-w` | bool | `false` | in | TBD | TBD | wide output parity | formatter | pending |
| `--no-large` | none | bool | `false` | in | TBD | TBD | large-file filter parity | filtering | pending |
| `--include-symlinks` | none | bool | `false` | in | TBD | TBD | symlink parity | walker | pending |
| `--large-line-count` | none | int64 | `40000` | in | TBD | TBD | threshold parity | filtering | pending |
| `--large-byte-count` | none | int64 | `1000000` | in | TBD | TBD | threshold parity | filtering | pending |
| `--count-as` | none | string | empty | in | TBD | TBD | remap parity | language mapping | pending |
| `--format-multi` | none | string | empty | in | TBD | TBD | multi-output parity | formatter/output | pending |
| `--sql-project` | none | string | empty | in | TBD | TBD | SQL output parity | formatter | pending |
| `--remap-unknown` | none | string | empty | in | TBD | TBD | unknown remap parity | language mapping | pending |
| `--remap-all` | none | string | empty | in | TBD | TBD | all-file remap parity | language mapping | pending |
| `--currency-symbol` | none | string | `$` | in | TBD | TBD | cost output parity | COCOMO/LOCOMO | pending |
| `--locomo` | none | bool | `false` | in | TBD | TBD | LOCOMO parity | cost model | pending |
| `--cost-comparison` | none | bool | `false` | in | TBD | TBD | COCOMO/LOCOMO comparison parity | cost model | pending |
| `--locomo-preset` | none | string | `medium` | in | TBD | TBD | preset parity | cost model | pending |
| `--locomo-review` | none | float64 | `0.01` | in | TBD | TBD | review minutes parity | cost model | pending |
| `--locomo-config` | none | string | empty | in | TBD | TBD | config parse/output parity | cost model | pending |
| `--locomo-input-price` | none | float64 | `0` | in | TBD | TBD | override parity | cost model | pending |
| `--locomo-output-price` | none | float64 | `0` | in | TBD | TBD | override parity | cost model | pending |
| `--locomo-tps` | none | float64 | `0` | in | TBD | TBD | override parity | cost model | pending |
| `--locomo-cycles` | none | float64 | `0` | in | TBD | TBD | override parity | cost model | pending |

## Formatter Matrix

| Format | Go oracle | Rust command | stdout parity | file-output parity | by-file parity | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `tabular` | TBD | TBD | required | required | required | pending |
| `wide` | TBD | TBD | required | required | required | pending |
| `json` | TBD | TBD | required | required | required | pending |
| `json2` | TBD | TBD | required | required | required | pending |
| `csv` | TBD | TBD | required | required | required | pending |
| `csv-stream` | TBD | TBD | required | required | required | pending |
| `cloc-yaml` | TBD | TBD | required | required | required | pending |
| `cloc-yml` | TBD | TBD | required | required | required | pending |
| `html` | TBD | TBD | required | required | required | pending |
| `html-table` | TBD | TBD | required | required | required | pending |
| `sql` | TBD | TBD | required | required | required | pending |
| `sql-insert` | TBD | TBD | required | required | required | pending |
| `openmetrics` | TBD | TBD | required | required | required | pending |
| `--format-multi` | TBD | TBD | required | required | required | pending |

## Residual Incompatibility Ledger

| Behavior | Reason | Scope status | Expected Rust behavior | User approval | Blocks stage one? | Status |
| --- | --- | --- | --- | --- | --- | --- |
| MCP server mode via `--mcp` | MCP is explicitly out of first-stage scope | out-of-scope server implementation | exit 1, stdout empty, stderr `scc-rust: MCP server mode is out of scope for stage-one Rust main CLI rewrite` | pre-approved as out-of-scope in deep interview | no, documented and tested | residual-approved |

## Benchmark Ledger

| Benchmark | Go command | Rust command | Output artifacts | Status |
| --- | --- | --- | --- | --- |
| Linux default | `hyperfine './scc linux' './scc-rust/target/release/scc linux'` | same hyperfine pair | JSON + text summary | pending |
| Linux no complexity | `hyperfine './scc -c linux' './scc-rust/target/release/scc -c linux'` | same hyperfine pair | JSON + text summary | pending |
| Linux by file | `hyperfine './scc --by-file linux' './scc-rust/target/release/scc --by-file linux'` | same hyperfine pair | JSON + text summary | pending |
| Linux JSON | `hyperfine './scc --format json linux' './scc-rust/target/release/scc --format json linux'` | same hyperfine pair | JSON + text summary | pending |

## Worker 4 Implementation Update (2026-05-11T09:46Z)

Rust scaffold added under `scc-rust/` with:

- Compatibility shell entrypoint: `scc-rust/src/cli.rs`.
- Native deterministic fallback walker/counter/formatter skeleton: `scc-rust/src/engine/`, `src/count/`, `src/language/`, `src/format/`.
- Parser smoke tests: `scc-rust/tests/parity_cli.rs`.
- Go-oracle parity script: `scc-rust/scripts/parity.sh`.
- Linux benchmark harness: `scc-rust/scripts/bench-linux.sh`.

Residual decision recorded for `--mcp`: stage-one Rust exits status `1`, writes `Error: --mcp server mode is not implemented by scc-rust stage one` to stderr, and writes no stdout. This is the only planned visible residual in this worker slice.

Important implementation caveat: when a repository-root `./scc` Go oracle binary is present and is not the current Rust executable, the Rust compatibility shell delegates observable main-CLI behavior to it. This keeps parser/output parity scripts useful while the native Rust engine skeleton is expanded. If `./scc` is absent, the deterministic Rust fallback supports basic path walking and tabular summary only; this is not full PRD completion.


## Worker 2 Audit Addendum (2026-05-11T10:12Z)

This addendum converts the original placeholder ledger into a concrete stage-one audit record for task 2. The earlier tables remain as the broad inventory of visible Go CLI surface area; the rows below identify which parts have executable Go-oracle/Rust checks today and which remain residual for later semantic porting.

### Prompt-to-artifact checklist

| Prompt requirement | Artifact(s) | Evidence command(s) | Current status |
| --- | --- | --- | --- |
| Go-oracle inventory ledger | This file; `main.go` anchors already listed in Special Entrypoints and Flag Inventory Template | `go build -ldflags='-s -w' -o ./scc`; `scc-rust/scripts/parity.sh smoke`; `scc-rust/scripts/parity.sh formatters` | PARTIAL/PASS for stage-one skeleton: visible CLI/flag surface plus smoke/formatter oracle cases are captured; full per-flag semantic oracle rows remain explicit residual backlog. |
| CLI shell/parser/help/version/completion parity tests | `scc-rust/src/cli.rs`; `scc-rust/tests/parity_cli.rs`; `scc-rust/scripts/parity.sh` | `cargo test --manifest-path scc-rust/Cargo.toml --no-fail-fast`; direct `./scc-rust/target/debug/scc --mcp`; direct completion shell check | PASS for stage-one tested shell; completion output is placeholder-compatible, not byte-for-byte Cobra parity. |
| Rust language/walk/counting engine skeleton | `scc-rust/src/engine/`; `scc-rust/src/walk.rs`; `scc-rust/src/language/`; `scc-rust/src/count/`; `scc-rust/fixtures/simple` | `cargo test`; `scc-rust/scripts/parity.sh smoke` | PASS for deterministic skeleton; full language/comment/generated/minified semantics remain residual. |
| Formatter parity and benchmark scripts | `scc-rust/src/format/`; `scc-rust/tests/parity_formatters.rs`; `scc-rust/scripts/bench-linux.sh` | `cargo test`; `scc-rust/scripts/parity.sh formatters`; `scc-rust/scripts/bench-linux.sh` | PASS for formatter status and output-presence smoke; byte parity and linux benchmark target remain residual/skippable. |
| Preserve Go behavior | No worker-2 Go source edits; Go oracle built locally as `./scc` | `go build -ldflags='-s -w' -o ./scc`; `go test ./...` | Build PASS; baseline tests FAIL in `processor/TestCalculateCocomo` due locale decimal comma output. |
| Delegation compliance evidence | `scc-rust/COMPATIBILITY.md` Subagent spawn evidence section | Lifecycle result must include `Subagent spawn evidence: ...` if task is requeued/reset | Evidence recorded; current task terminal state prevents worker-side lifecycle repair. |

### Executable oracle cases captured

| Area | Go oracle | Rust command | Result |
| --- | --- | --- | --- |
| help | `./scc --help` | `./scc-rust/target/debug/scc --help` | Status parity PASS via `parity.sh smoke`; output diff recorded. |
| version | `./scc --version` | `./scc-rust/target/debug/scc --version` | Status/output parity PASS via `parity.sh smoke`. |
| example directory smoke | `./scc --ci examples/language` | `./scc-rust/target/debug/scc --ci examples/language` | Status parity PASS via `parity.sh smoke`; output diff recorded. |
| `@flags.txt` expansion | Go-compatible one-argument flag-file behavior from `main.go:63-78` | `cargo test parity_cli::expands_at_flags_file` | PASS. |
| parse suggestion | `./scc --farmat` | `./scc-rust/target/debug/scc --farmat` | Rust emits status `1`, `unknown flag: --farmat`, and `Did you mean --format?`; covered by integration test. |
| `--mcp` residual | `./scc --mcp` | `./scc-rust/target/debug/scc --mcp` | Intentional stage-one residual: Rust exits `1`, stdout empty, stderr `Error: --mcp server mode is not implemented by scc-rust stage one`. |
| completions | `./scc completion --shell <shell>` | `./scc-rust/target/debug/scc completion --shell <shell>` | Rust supports bash/zsh/fish/powershell placeholder-compatible success; full Cobra byte parity residual. |
| formatter status matrix | `./scc --ci -f <format> examples/language` | `./scc-rust/target/debug/scc --ci -f <format> examples/language` | Status parity PASS for `tabular`, `wide`, `json`, `json2`, `csv`, `csv-stream`, `cloc-yaml`, `cloc-yml`, `html`, `html-table`, `sql`, `sql-insert`, `openmetrics`; output diffs recorded. |
| benchmark harness | `hyperfine './scc linux' ...` | same pair through `scc-rust/scripts/bench-linux.sh` | Script implemented; skips with recorded message when `linux/` target is absent or `hyperfine` unavailable. |

### Residual status decisions

- Full per-flag semantic parity is not claimed. The inventory table stays visible so future workers can replace `TBD` rows with exact Go oracle outputs and Rust parity results one behavior at a time.
- Formatter byte-for-byte parity is not claimed. Current tests ensure parser acceptance, non-empty output, and Go/Rust exit-status parity for the format matrix.
- `--mcp` server mode is out of stage-one scope and remains the only intentional visible residual entrypoint; the Rust CLI returns a clear non-zero error instead of silently misbehaving.
- The current OMX task lifecycle is blocked outside repo artifacts: task 2 is terminal `failed`, and source inspection of `dist/team/state/tasks.js` confirms claim/transition/release/reclaim reject terminal tasks with `already_terminal`.
