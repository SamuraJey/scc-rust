# scc-rust

Succinct Code Counter in Rust. Count source files, lines, blank lines, comments,
code, and complexity across large repositories with a fast native binary.

`scc-rust` is an independent Rust implementation inspired by the original `scc`
command-line experience. It is not a Go wrapper: language detection, walking,
counting, formatting, and performance work live in this repository.

## Features

- Fast multi-threaded directory walking and file processing.
- Counts files, physical lines, blank lines, comments, code, and complexity.
- Supports COCOMO and LOCOMO cost estimates.
- Supports ULOC and DRYness metrics.
- Understands ignore files: `.ignore`, `.gitignore`, `.sccignore`, and
  `.gitmodules`.
- Can include/exclude extensions, files, directories, symlinks, generated files,
  minified files, duplicates, binary files, and large files.
- Output formats include tabular, wide, JSON, JSON2, CSV, CSV stream, cloc YAML,
  HTML, SQL, SQL insert, and OpenMetrics.
- Ships a generated language database with hundreds of language definitions.

## Install

Install Rust with [`rustup`](https://rustup.rs/), then build from source with
Cargo:

```sh
cargo build --release
./target/release/scc --version
```

Linux:

```sh
cargo build --release --locked
install -Dm755 target/release/scc ~/.local/bin/scc
scc --version
```

macOS:

```sh
cargo build --release --locked
mkdir -p ~/.local/bin
install -m 755 target/release/scc ~/.local/bin/scc
scc --version
```

Windows PowerShell:

```powershell
cargo build --release --locked
New-Item -ItemType Directory -Force "$env:USERPROFILE\bin" | Out-Null
Copy-Item target\release\scc.exe "$env:USERPROFILE\bin\scc.exe" -Force
& "$env:USERPROFILE\bin\scc.exe" --version
```

Add the chosen install directory to your `PATH` if it is not already there.
macOS builds are intentionally local-only: the release workflow does not build
or publish macOS artifacts.

## Usage

Count the current directory:

```sh
scc .
```

Count a specific repository:

```sh
scc path/to/repo
```

List supported languages and extensions:

```sh
scc --languages
```

Show per-file output:

```sh
scc --by-file path/to/repo
```

Emit JSON or CSV for automation:

```sh
scc --format json path/to/repo
scc --format csv --output counts.csv path/to/repo
```

Limit by extension and skip complexity work:

```sh
scc --include-ext rs,toml --no-complexity path/to/repo
```

Use multiple output formats in one run:

```sh
scc --format-multi json:counts.json,csv:counts.csv path/to/repo
```

## Compatibility

The binary name and CLI are intentionally close to `scc` so existing scripts are
easy to test against this Rust implementation. Compatibility is a hard gate for
flags, parser behavior, output shapes, language detection, sorting, and exit
codes unless a known upstream counting bug is intentionally fixed here.

Intentional differences from the Go oracle are documented in
[`docs/go-oracle-bugs.md`](docs/go-oracle-bugs.md). These are cases where the
Rust implementation keeps corrected behavior instead of copying a known scanner
or ignore-rule bug.

## Development

Minimum local checks before submitting changes:

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Useful smoke checks:

```sh
./target/release/scc --languages
./target/release/scc --by-file tests
./target/release/scc --format json fixtures/simple
```

Benchmark helpers and stored analysis live under [`benchmarks/`](benchmarks/) and
[`scripts/`](scripts/). Large benchmark repositories are expected under
`benchmark_repos/` and are not part of the source tree.

## Continuous integration

GitHub Actions runs the same Rust quality gate on pushes and pull requests:
formatting, tests, clippy with warnings denied, and a release build. The workflow
is defined in [`.github/workflows/ci.yml`](.github/workflows/ci.yml).

## Releases

Pushing a `v*` tag builds release binaries on Linux and Windows, packages them
with the README and license, writes `SHA256SUMS`, and publishes the assets to the
matching GitHub Release. macOS users should build locally from source using the
instructions above. The workflow is defined in
[`.github/workflows/release.yml`](.github/workflows/release.yml).

```sh
git tag v0.0.2
git push origin v0.0.2
```

The release workflow can also be run manually with an existing tag; leaving the
manual tag input empty builds archives without publishing a release.

## License

MIT
