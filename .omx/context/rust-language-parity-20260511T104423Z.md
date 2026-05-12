# Context: Rust language parity implementation

Task statement: In autopilot mode, implement what is missing in the Rust rewrite around language support: port the original repository language database into `scc-rust`, including extensions, filenames, shebangs, keywords, line comments, multi-line comments, quotes/docstrings where practical, and improve counting/detection parity. Use context7 for Rust/library documentation.

Desired outcome:
- Rust CLI recognizes the main repository language database rather than the old 12-language hardcoded subset.
- `--languages` lists repository languages/extensions/filenames from `languages.json`.
- Detection supports extension, multi-extension, filename, shebang, and keyword disambiguation such as CloudFormation JSON/YAML.
- Counting uses per-language line comments, block comments, quotes/docstrings, and complexity checks rather than global comment heuristics.
- Tests/build/clippy pass; parity smoke improves versus `/usr/bin/scc` where comparable.

Known facts/evidence:
- Current Rust language module has a hardcoded 12-language subset in `scc-rust/src/language/mod.rs`.
- Root `languages.json` has 364 entries; installed `/usr/bin/scc --languages` reports 358 entries for its version.
- Previous benchmark showed Linux C/H counts were badly wrong because Rust treated `#` globally as comment, including C preprocessor lines.
- Context7 docs consulted: Rust std `HashMap`/`OnceCell`, serde_json typed parsing, ignore crate `WalkBuilder`.

Constraints:
- No remote push.
- Prefer no new dependency unless clearly needed; workspace network is restricted.
- Keep changes local/reversible and verified.
- Lore commit protocol if committing.

Unknowns/open questions:
- Full byte-for-byte Go parser parity is beyond one small patch; aim for large coverage and measurable parity improvement.
- Root `languages.json` may be newer than installed `/usr/bin/scc`; source repo is the implementation target.

Likely touchpoints:
- `scc-rust/src/language/mod.rs`
- `scc-rust/src/count/mod.rs`
- `scc-rust/src/engine/mod.rs`
- `scc-rust/tests/*`
- `scc-rust/scripts/*`
