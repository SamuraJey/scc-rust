# Ralph implementation evidence: Rust language parity

## Implemented
- Generated static Rust metadata from root `languages.json` into `scc-rust/src/language/generated.rs` using `scc-rust/scripts/generate-languages.py`.
- Replaced 12-language hardcoded detector with generated language index supporting extensions, multi-extensions, filenames, shebangs, and keyword disambiguation.
- Reworked counting to use per-language line comments, block comments, quotes/docstrings, nested block state, language complexity checks, and `--uloc`-gated ULOC counting.
- Updated extension filtering/count-as to use scc-style multi-extension matching.
- Added regression coverage for language count, filename/shebang/shared-extension detection, C preprocessor counting, and ULOC default behavior.

## Fresh verification
- `cargo fmt --manifest-path scc-rust/Cargo.toml --check`: PASS
- `cargo clippy --manifest-path scc-rust/Cargo.toml --all-targets -- -D warnings`: PASS
- `cargo test --manifest-path scc-rust/Cargo.toml`: PASS (18 integration/unit tests)
- `cargo build --manifest-path scc-rust/Cargo.toml --release`: PASS
- `scc-rust/scripts/parity.sh --case smoke`: PASS statuses; help/examples output diffs still recorded as expected residual formatter/help parity gaps.

## Coverage evidence
- `scc-rust/target/release/scc --languages | wc -l`: 364 source languages.
- `scc-rust/target/release/scc -f json examples/language`: 147 languages, 150 files, 67,925 lines, 19,248 code, 37,606 comments, 11,071 blanks, ULOC 0 without `--uloc`.

## Known residuals
- Installed `/usr/bin/scc` reports 358 languages; root `languages.json` has 364 and is the source target for this patch.
- Count parser is still not byte-for-byte equivalent to Go's trie-based parser and is slower on very large trees.
- Formatter/output exact parity, ignore-file semantics, and full walker performance remain separate PRD gaps.
