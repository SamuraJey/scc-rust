# Test Spec: Rust language parity expansion

## Unit/integration checks
1. `--languages` coverage:
   - output contains legacy/current source languages beyond the old subset;
   - count is >= 350;
   - includes filename aliases.
2. Detection/filtering:
   - `Dockerfile`, `Makefile`, `LICENSE`, `script.py` shebang, `.tsx`, `.mjs`, `.pyi`, `.markdown`, `foo.d.ts` are counted under expected languages.
   - CloudFormation JSON with AWS keywords maps to `CloudFormation (JSON)` while plain JSON maps to `JSON`.
3. Counting:
   - C preprocessor lines count as code;
   - `//` and `/* */` comments count as comments for C/Rust;
   - Python triple-quoted docstring-only blocks count as comments;
   - complexity uses language-specific checks enough to preserve existing behavior.
4. Existing behavior:
   - existing formatter/filter/symlink/min-gen/duplicate tests pass.

## Verification commands
- `cargo fmt --manifest-path scc-rust/Cargo.toml --check`
- `cargo clippy --manifest-path scc-rust/Cargo.toml --all-targets -- -D warnings`
- `cargo test --manifest-path scc-rust/Cargo.toml`
- `scc-rust/scripts/parity.sh --case smoke`
- Targeted comparison against `/usr/bin/scc` on `examples/language` and `linux -i c,h` if time permits.

## Review cycle 1 regression additions
- Add tests for blank lines inside Rust block comments and Python docstrings.
- Add tests for Lua prefix block comments (`--[[...]]`) and Rust nested block comments on one line.
- Add a test showing `--include-ext lua` on `xmake.lua` reports Lua rather than XMake.
- Add a generated metadata freshness test or check command that regenerates and verifies no diff.
