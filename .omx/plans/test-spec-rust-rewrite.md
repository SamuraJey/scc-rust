# Test Spec: Rust CLI Rewrite For scc

Status: consensus-approved planning artifact
Created: 2026-05-11T09:23:26Z
PRD: `.omx/plans/prd-rust-rewrite.md`
Phase 0 ledger: `.omx/plans/rust-cli-compat-ledger.md`

## Test Objective

Prove that the Rust implementation under `scc-rust/` is a stage-one drop-in replacement for the current Go main CLI, except for explicitly documented residual behavior around MCP server mode. Compatibility is a hard gate; performance evidence is required but has no fixed numeric threshold.

## Required Test Layers

### 1. Baseline Go Oracle

Before collecting golden output:

```sh
go test ./...
go build -ldflags="-s -w" -o ./scc
```

Every compatibility row in `.omx/plans/rust-cli-compat-ledger.md` must define:

- Go oracle command.
- Rust command.
- Expected exit status.
- stdout expectation.
- stderr expectation.
- Generated file expectation, when applicable.
- Normalization rule, if any.

### 2. Rust Build And Static Checks

Expected command shapes after `scc-rust/` exists:

```sh
cargo fmt --manifest-path scc-rust/Cargo.toml --check
cargo clippy --manifest-path scc-rust/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path scc-rust/Cargo.toml
cargo build --manifest-path scc-rust/Cargo.toml --release
```

These checks must pass before benchmark results are accepted.

### 3. CLI Parser And Shell Compatibility

Black-box parity must compare Go and Rust:

```sh
./scc <args>
./scc-rust/target/release/scc <args>
```

For each case, compare status, stdout, stderr, and files.

Required cases:

- `--help`
- `--version`
- no args, defaulting to `.`
- explicit file path
- explicit directory path
- missing path, expecting Go-compatible error and exit `1`
- `@flags.txt` with LF, CRLF, and no terminal newline
- unknown flag, including similar-flag suggestion cases such as `--farmat` and `--no-gignore`
- invalid regex for `--not-match`
- invalid output format
- invalid `--cocomo-project-type`
- invalid `--count-as`
- invalid remap syntax
- every shorthand defined in `main.go`
- repeated/multi-value flags: `--include-ext`, `--exclude-ext`, `--exclude-file`, `--exclude-dir`, `--generated-markers`, `--not-match`
- `completion --shell bash`
- `completion --shell zsh`
- `completion --shell fish`
- `completion --shell powershell`
- `completion --shell invalid-shell`

`--mcp` case:

- It must appear in the ledger.
- Stage-one server mode is not implemented.
- The selected Rust behavior must be explicit and tested for status/stdout/stderr.
- The final residual ledger must report it as out-of-scope unless the user later changes scope.

### 4. Path, Ignore, And Walk Semantics

Required parity dimensions:

- Default denylist: `.git`, `.hg`, `.svn`.
- `.gitignore`.
- `.ignore`.
- `.sccignore`.
- `.gitmodules`.
- `--no-ignore`.
- `--no-scc-ignore`.
- `--no-gitignore`.
- `--no-gitmodule`.
- `--count-ignore`.
- `--include-symlinks`.
- hidden files.
- explicit files even when directory ignores apply.
- include extension filter.
- exclude extension filter overriding include.
- exclude filename filter.
- regex `--not-match` against files and directories.
- binary file detection and `--binary`.
- large-file filtering with `--no-large`, `--large-line-count`, `--large-byte-count`.

Required command shape:

```sh
scc-rust/scripts/parity.sh --case ignore-paths
```

The script should run Go oracle and Rust candidate commands and produce a pass/fail table.

### 5. Language And Counting Parity

Required parity coverage:

- `languages.json` loading or generated equivalent.
- filename-based language detection.
- extension-based language detection.
- shebang-based language detection.
- ambiguous/shared extensions.
- remap flags: `--remap-unknown`, `--remap-all`.
- `--count-as`.
- line comments, multi-line comments, nested multi-line comments.
- string and escape handling.
- Python docstring handling.
- blank/code/comment line classification.
- complexity counting and `--no-complexity`.
- ULOC and `--uloc`.
- dryness and `--dryness`.
- duplicate filtering and `--no-duplicates`.
- minified/generated detection and ignore flags.
- COCOMO.
- LOCOMO.
- `--cost-comparison`.

Fixture sources:

- `examples/`
- `processor/workers_test.go`
- `processor/workers_regression_test.go`
- `processor/detector_test.go`
- `processor/file_test.go`
- `processor/cocomo_test.go`
- `processor/locomo_test.go`
- selected `linux/` slices before full Linux benchmark

### 6. Formatter Parity

Every dispatched format must have Go-vs-Rust golden coverage:

- `tabular`
- `wide`
- `json`
- `json2`
- `csv`
- `csv-stream`
- `cloc-yaml`
- `cloc-yml`
- `html`
- `html-table`
- `sql`
- `sql-insert`
- `openmetrics`
- `--format-multi`

Required command matrix:

```sh
./scc --ci -f <format> examples/language
./scc-rust/target/release/scc --ci -f <format> examples/language
./scc --by-file --ci -f <format> examples/language
./scc-rust/target/release/scc --by-file --ci -f <format> examples/language
```

File-output cases:

```sh
./scc -f <format> -o /tmp/go-output examples/language
./scc-rust/target/release/scc -f <format> -o /tmp/rust-output examples/language
diff -u /tmp/go-output /tmp/rust-output
```

`--format-multi` must compare all generated files and stdout targets.

Normalization rules:

- Allowed only for inherently variable fields that are variable in Go as well.
- Must be documented in the ledger.
- No blanket normalization of formatter bodies.

### 7. Determinism Tests

Run the same Rust command repeatedly and compare output:

```sh
for i in 1 2 3 4 5 6 7 8 9 10; do
  ./scc-rust/target/release/scc --ci examples/language > "/tmp/scc-rust-$i.out"
done
diff -q /tmp/scc-rust-1.out /tmp/scc-rust-10.out
```

Repeat for:

- default summary.
- `--by-file`.
- `--format json`.
- `--format csv`.
- selected `linux/` subtree.

### 8. Benchmark Tests

Primary target: local `linux/`.

Expected script:

```sh
scc-rust/scripts/bench-linux.sh
```

Minimum direct commands:

```sh
hyperfine './scc linux' './scc-rust/target/release/scc linux'
hyperfine './scc -c linux' './scc-rust/target/release/scc -c linux'
hyperfine './scc --by-file linux' './scc-rust/target/release/scc --by-file linux'
hyperfine './scc --format json linux' './scc-rust/target/release/scc --format json linux'
```

Capture:

- Hyperfine JSON and text output.
- Build commands for Go and Rust.
- Git SHA.
- CPU count.
- OS.
- Rust profile.
- Runtime mean/stddev.
- Memory evidence where available, e.g. `/usr/bin/time -v`.

Benchmark acceptance:

- Benchmark must run after parity gates pass.
- No hard speedup threshold.
- Any regression or unexpected result must be reported, not hidden.
- Performance work cannot override compatibility failures.

## Residual Incompatibility Policy

The final report must include a residual incompatibility ledger even if it only contains `--mcp`. Each row must include:

- Behavior.
- Reason.
- Scope status.
- User approval status.
- Expected follow-up.
- Whether it blocks stage-one completion.

Unapproved residuals other than the explicit stage-one MCP server exclusion block completion.

## Completion Gate

The Rust rewrite is not complete until:

- Go oracle baseline passed before golden capture.
- Rust fmt/clippy/test/build passed.
- Compatibility ledger is complete.
- Parser/help/completion parity passed.
- Path/ignore parity passed.
- Language/counting parity passed.
- Formatter parity passed for every current format.
- Deterministic output tests passed.
- Local `linux/` benchmark completed and reported.
- Residual incompatibility ledger is present and contains no unapproved blocker.
