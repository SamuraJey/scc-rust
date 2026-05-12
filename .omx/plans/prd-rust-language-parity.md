# PRD: Rust language parity expansion

## Decision
Port the source repository language database into the Rust rewrite through generated static Rust data derived from root `languages.json`, then use it for `--languages`, file detection, and per-language counting rules.

## Drivers
1. The current Rust CLI only supports a 12-language subset and therefore undercounts broad repositories.
2. Original `scc` behavior is data-driven: extensions, filenames, shebangs, keywords, comments, quotes, and complexity rules live in the language database.
3. Dependency/network risk is lower if generated static data is committed instead of parsing JSON at runtime with new crates.
4. Counting correctness on C/C++/headers is blocked by global comment heuristics.

## Scope
- Generate `scc-rust/src/language/generated.rs` from root `languages.json`.
- Replace hardcoded detection with generated language metadata.
- Support:
  - extension and multi-extension lookup;
  - exact filename lookup;
  - shebang lookup;
  - keyword disambiguation for shared extensions;
  - `--languages` rendering from generated metadata;
  - per-language line comments, block comments, quote skipping, docstring comments, complexity checks.
- Add regression tests for coverage and key detections/counting.

## Non-goals
- Exact byte-for-byte formatter parity.
- Full Go worker/pipeline performance parity.
- Complete `.gitignore`/`.ignore` walker parity in this slice.
- Exact implementation of all original parser edge cases; this is a large parity step, not final equivalence.

## Acceptance criteria
- `scc-rust --languages` reports hundreds of languages from the repository language database and includes known missing languages such as C#, CSS, YAML, Dockerfile, Makefile, CloudFormation.
- Rust no longer misses existing extensions for currently supported languages (`mjs`, `cjs`, `tsx`, `pyi`, `markdown`, C++ module/header extensions, etc.).
- Detection classifies filename/shebang/special cases: `Dockerfile`, `Makefile`, `LICENSE`, `#!/usr/bin/env python3`, and CloudFormation JSON.
- C preprocessor lines are code, not comments.
- `cargo fmt`, `cargo clippy --all-targets -D warnings`, and `cargo test` pass.
- Parity smoke (`scripts/parity.sh --case smoke`) status remains pass.

## Risks
- Generated file size is large but deterministic and avoids runtime dependency risk.
- Installed `/usr/bin/scc` may not exactly match root `languages.json`; tests should validate source coverage, while benchmark/parity notes can distinguish installed-original gaps.

## Review cycle 1 addendum
Code review returned REQUEST CHANGES and architect WATCH. The next implementation pass must:
- Count blank physical lines inside active block comments and active docstring-comment quotes as comments.
- Prefer multiline openers over line-comment prefixes where the opener is more specific, e.g. Lua `--[[` before `--`.
- Handle nested multiline comments on the same physical line for nested languages such as Rust.
- Match original include-ext behavior by allowing extension-forced detection to bypass filename aliases where an allowlist is active.
- Add a generated-language freshness check so `generated.rs` cannot drift from root `languages.json` silently.
