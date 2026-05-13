# Known Go `scc` oracle bugs intentionally not copied

This Rust implementation normally preserves Go `scc` user-facing behavior. The exceptions below are cases where the Go implementation has a demonstrable counting or filtering bug. Rust keeps the corrected behavior and accepts the resulting parity delta.

## 1. Python empty triple-quoted docstrings do not close in Go

- **Go behavior:** a standalone empty Python triple-quoted string such as `""""""` can leave the scanner in docstring state, causing following blank/code/comment lines to be classified as docstring/comment until another triple quote is seen.
- **Why this is a Go bug:** Python closes `""""""` immediately; subsequent lines are normal Python syntax.
- **Rust behavior:** closes the empty docstring immediately. Regression: `python_empty_docstring_closes_immediately` in `src/count/mod.rs`.
- **Intentional divergence:** Rust may report fewer comments and more blanks/code than Go for files that contain this malformed scanner edge case.

## 2. Python docstring closer followed by a Python comment is counted as code in Go

- **Go behavior:** a line closing a docstring with non-whitespace after the delimiter, for example `"""#"`, is counted as code.
- **Why this is a Go bug:** the suffix starts with Python `#`, so it is a comment, not code.
- **Rust behavior:** keeps the closing line as comment/docstring content. Regression: `python_docstring_closer_with_comment_suffix_stays_comment` in `src/count/mod.rs`.
- **Intentional divergence:** generated CPython encoding tables can differ from Go by one code/comment line per affected file.

## 3. Empty Go raw strings keep string state in Go

- **Go behavior:** an empty raw string literal `` ``, for example in `strings.Replace(x, `"`, ``, -1)`, can leave the scanner in string state and count later comment/blank lines as code.
- **Why this is a Go bug:** the raw string closes immediately at the second backtick.
- **Rust behavior:** closes the raw string immediately. Regression: `go_empty_raw_string_closes_immediately` in `src/count/mod.rs`.
- **Intentional divergence:** Go files containing empty raw string literals may have lower Rust code counts and higher comment/blank counts than Go.

## 4. NUL bytes at blank-state lines bypass Go binary detection

- **Go behavior:** binary detection is only reached from selected scanner states, so a NUL byte that is the first non-whitespace byte on a line can be counted as code instead of suppressing the file as binary.
- **Why this is a Go bug:** Go `scc` documents binary detection via NUL bytes; NUL location should not depend on scanner state.
- **Rust behavior:** suppresses any file containing NUL by default, unless `--binary` is set. Regression: `nul_on_blank_line_is_skipped_as_binary` in `tests/walk_binary_symlink.rs`.
- **Intentional divergence:** `benchmark_repos/cpython/Modules/_xxtestfuzz/fuzz_csv_reader_corpus/test.csv` remains counted by Go and skipped by Rust by design.

## 5. Root-anchored gitignore wildcard matches nested basenames in Go

- **Go behavior:** a root-anchored pattern like `/*.yml` can ignore nested files whose basename matches `*.yml`.
- **Why this is a Go bug:** gitignore semantics anchor `/` to the directory containing the ignore file; `/*.yml` should match only root-level `.yml` files.
- **Rust behavior:** applies root anchoring correctly. Regression: `anchored_file_wildcard_matches_root_only` in `tests/path_filters.rs`.
- **Intentional divergence:** repos such as Prometheus can have additional nested YAML files counted by Rust that Go incorrectly ignores.

## 6. CMake equal-delimited bracket comments are not parsed as blocks in Go

- **Go behavior:** CMake documentation comments using equal-delimited bracket syntax, for example `#[==[ ... #]==]`, are not kept in block-comment state. Go counts most body lines as code.
- **Why this is a Go bug:** CMake bracket comments permit any matching number of `=` characters between the brackets, not only `#[[ ... ]]`.
- **Rust behavior:** recognizes equal-delimited CMake bracket comments and counts the whole block as comment. Regression: `cmake_equal_delimited_bracket_comment_is_comment` in `src/count/mod.rs`.
- **Intentional divergence:** CMake module documentation blocks can show fewer Rust code lines and more comment lines than Go.

## 7. Fortran `!===` separator comments are counted as code in Go

- **Go behavior:** a Fortran line beginning with `!=` can be counted as code, including common separator comments like `!=======================================================================`.
- **Why this is a Go bug:** in Fortran, `!` starts a line comment regardless of the following `=` characters.
- **Rust behavior:** treats `!===...` separator lines as comments. Regression: `fortran_bang_equals_line_is_comment` in `src/count/mod.rs`.
- **Intentional divergence:** Fortran files using `!===` separators can have one fewer Rust code line and one more Rust comment line than Go.

## 8. Gitignore root-directory negation is not traversed in Go

- **Go behavior:** a root ignore such as `/*` followed by `!/*/` can still suppress every top-level directory, producing an empty result for repositories that use the pattern to ignore only root files.
- **Why this is a Go bug:** gitignore negation re-includes the matched root directories, so their descendants are eligible for counting.
- **Rust behavior:** traverses re-included root directories while still ignoring root files. Regression: `ignore_negation_reincludes_root_directories` in `tests/path_filters.rs`.
- **Intentional divergence:** repositories such as CMSSW can be fully counted by Rust while Go reports zero files.

## 9. Gitignore directory re-inclusion does not always restore descendants in Go

- **Go behavior:** an ignored directory can remain excluded even after a later negation re-includes the directory name or path, for example `.dart_tool/` plus `!.dart_tool`, `/third_party/` plus `!accessibility/`, or `node_modules` plus fixture-local `!node_modules`.
- **Why this is a Go bug:** gitignore negation can re-include directories so their descendants become eligible for later matching and traversal.
- **Rust behavior:** applies directory re-inclusion to descendants, including unanchored names, explicit paths, and `**/` patterns. Regressions: `ignore_negation_reincludes_nested_directory_name`, `ignore_negation_reincludes_directory_path_children`, `ignore_double_star_matches_zero_or_more_directories`, and `ignore_double_star_slash_respects_component_boundaries` in `tests/path_filters.rs`.
- **Intentional divergence:** Rust can count fixture directories that Go incorrectly prunes, such as Flutter `third_party/accessibility` and Next.js fixture `node_modules`.

## 10. C# interpolated verbatim strings with doubled quotes leak string state in Go

- **Go behavior:** C# lines such as `$@"""{path}"""` can leave the scanner in string state, causing following blank/comment lines to be counted as code.
- **Why this is a Go bug:** C# doubled quotes inside verbatim strings are escaped quote characters; the string is closed on the same line here.
- **Rust behavior:** does not leak string state past this line. Regression: `csharp_interpolated_verbatim_quoted_quotes_do_not_leak_string_state` in `src/count/mod.rs`.
- **Intentional divergence:** C# files with this string form can have fewer Rust code lines and more blank/comment lines than Go.

## 11. Ambiguous `.tex` files can be classified inconsistently in Go

- **Go behavior:** the same `.tex` file can be reported as `LaTeX` when counted directly and as `TeX` when counted as part of a larger tree.
- **Why this is a Go bug:** language detection for a file should not depend on traversal context or map iteration order.
- **Rust behavior:** keeps deterministic ambiguous-extension fallback behavior for `.tex`. Regression: `ambiguous_extension_defaults_match_original_language_choices` in `tests/language_filters.rs`.
- **Intentional divergence:** large repositories with many `.tex` files, such as Trilinos, can show language-name and complexity differences where Go chooses `TeX` during tree traversal.

## 12. Compound filenames ending in a known extension can be missed in Go

- **Go behavior:** files such as `pubspec.lock.json` can be skipped even though their final suffix is a supported language extension.
- **Why this is a Go bug:** a valid JSON file should still be countable when the filename has an extra compound segment before `.json`.
- **Rust behavior:** falls back from an unknown compound extension to the known suffix. Regression: `compound_extension_falls_back_to_known_suffix` in `tests/language_filters.rs`.
- **Intentional divergence:** repositories containing `*.lock.json` data, such as NixOS, can have additional JSON files counted by Rust.

## 13. Empty Python raw strings keep string state in Go

- **Go behavior:** an empty Python raw string literal such as `r''` or `r""` can leave the scanner in string state and count following blank/comment lines as code.
- **Why this is a Go bug:** the literal closes immediately at the second quote; the raw-string prefix changes escaping rules, not delimiter lifetime.
- **Rust behavior:** closes empty raw single- and double-quoted Python strings immediately.
- **Intentional divergence:** WebKit Python files such as `save-beacon.py` can have fewer Rust code lines and more blank lines than Go after an empty raw string.

## 14. C/C++ character literals containing `"` can leak string state in Go

- **Go behavior:** C/C++ character literals like `'"'` can be treated as opening a double-quoted string, suppressing later complexity markers and hiding later comments until another `"` is encountered.
- **Why this is a Go bug:** the double quote is data inside a character literal, not a string delimiter.
- **Rust behavior:** skips single-quoted C/C++ character literals as code without entering double-quote string state. Regression: `cpp_character_literal_double_quote_does_not_leak_string_state` in `src/count/mod.rs`.
- **Intentional divergence:** C/C++ files can report different code/comment/blank and complexity totals when Go's leaked string state masks later comments or control-flow markers.

## 15. Form-feed-prefixed line comments can be counted as code in Go

- **Go behavior:** a Perl line beginning with form feed before `#`, for example `\f# section`, can be counted as code rather than a line comment.
- **Why this is a Go bug:** form feed is whitespace in source text; after skipping it, `#` still starts the Perl line comment.
- **Rust behavior:** treats form feed as whitespace in generic language scanning, so the line is counted as comment.
- **Intentional divergence:** Perl assembler generator files in WebKit can have fewer Rust code lines and more comment lines than Go for form-feed section separators.
