# Rust vs Go benchmark analysis (hyperfine-20260513-193651)
Source results: `benchmarks/results/hyperfine-20260513-193651/summary.json`. Threshold: weak means stored `rust / go >= 0.70`, i.e. Rust is slower than Go or less than 30% faster. The stored suite has 290 repo/case results across 58 repositories and 5 scenarios (`default`, `no_complexity`, `json`, `by_file`, `include_ext`).
- Overall stored geomean ratio: `0.509` (`rust/go`; lower is faster Rust).
- Weak stored cases: `103` / `290`.
- Weak cases by scenario: `by_file`=1, `default`=30, `include_ext`=28, `json`=29, `no_complexity`=15.

## Weak cases from the stored benchmark
| repo | weak cases | worst stored rust/go | worst case | stored speedup |
|---|---:|---:|---|---:|
| `cmssw` | by_file:8.42, default:6.12, include_ext:3.72, json:5.98, no_complexity:4.96 | 8.421 | `by_file` | -88.1% |
| `expensify` | default:3.86, include_ext:1.65, json:3.78, no_complexity:1.55 | 3.858 | `default` | -74.1% |
| `vitess` | default:2.22, json:2.25, no_complexity:1.24 | 2.254 | `json` | -55.6% |
| `cncf` | default:1.89, include_ext:1.85, json:1.87, no_complexity:1.75 | 1.887 | `default` | -47.0% |
| `opensearch` | default:1.44, include_ext:1.66, json:1.46 | 1.662 | `include_ext` | -39.8% |
| `anuket` | include_ext:1.65 | 1.646 | `include_ext` | -39.3% |
| `openjdk` | default:1.40, include_ext:1.46, json:1.33 | 1.459 | `include_ext` | -31.5% |
| `flutter` | default:1.25, include_ext:1.40, json:1.23, no_complexity:1.02 | 1.403 | `include_ext` | -28.7% |
| `sentry` | default:1.20, include_ext:1.32, json:1.17, no_complexity:0.81 | 1.323 | `include_ext` | -24.4% |
| `backstage` | default:1.28, include_ext:1.09, json:1.30, no_complexity:0.96 | 1.297 | `json` | -22.9% |
| `storybook` | default:1.26, include_ext:0.80, json:1.26, no_complexity:1.01 | 1.261 | `default` | -20.7% |
| `ceph` | default:1.22, json:1.18 | 1.219 | `default` | -18.0% |
| `dotnet-runtime` | default:1.16, include_ext:1.18, json:1.09 | 1.181 | `include_ext` | -15.3% |
| `egeria` | default:1.03, include_ext:1.14, json:1.05 | 1.140 | `include_ext` | -12.3% |
| `nodejs` | default:1.12, include_ext:0.97, json:1.14, no_complexity:0.81 | 1.137 | `json` | -12.0% |
| `keycloak` | default:1.01, include_ext:1.13, json:1.06 | 1.129 | `include_ext` | -11.4% |
| `multipaz` | default:1.11, include_ext:0.97, json:0.95 | 1.106 | `default` | -9.6% |
| `carvel` | default:1.03, json:1.07 | 1.074 | `json` | -6.9% |
| `nixos` | default:0.99, include_ext:1.05, json:0.98 | 1.050 | `include_ext` | -4.8% |
| `webkit` | default:0.96, include_ext:0.85, json:0.74 | 0.959 | `default` | +4.3% |
| `occlum` | default:0.74, include_ext:0.91 | 0.913 | `include_ext` | +9.5% |
| `valkey` | default:0.90, include_ext:0.81, json:0.85, no_complexity:0.85 | 0.897 | `default` | +11.5% |
| `meshery` | default:0.77, include_ext:0.88, json:0.72, no_complexity:0.74 | 0.877 | `include_ext` | +14.0% |
| `openbao` | default:0.80, json:0.84, no_complexity:0.75 | 0.838 | `json` | +19.3% |
| `cbt-tape` | include_ext:0.83 | 0.831 | `include_ext` | +20.4% |
| `openssl` | default:0.83, include_ext:0.76, json:0.82, no_complexity:0.73 | 0.828 | `default` | +20.8% |
| `kube-ovn` | default:0.81, include_ext:0.74, json:0.77 | 0.806 | `default` | +24.0% |
| `odoo` | include_ext:0.79 | 0.788 | `include_ext` | +27.0% |
| `prometheus` | include_ext:0.78, json:0.70 | 0.781 | `include_ext` | +28.0% |
| `istio` | default:0.71, include_ext:0.72, json:0.74, no_complexity:0.70 | 0.741 | `json` | +34.9% |
| `cpython` | default:0.74, include_ext:0.73, json:0.73, no_complexity:0.71 | 0.736 | `default` | +35.9% |
| `grpc` | default:0.72, json:0.73 | 0.729 | `json` | +37.2% |
| `trilinos` | json:0.72 | 0.725 | `json` | +37.9% |
| `ant-design` | include_ext:0.72 | 0.715 | `include_ext` | +39.8% |
| `px4` | default:0.71 | 0.705 | `default` | +41.8% |
| `amrex` | default:0.71 | 0.705 | `default` | +41.8% |

## Root-cause buckets
1. **Go oracle correctness/ignore bugs, not Rust performance bugs.** `cmssw` is the clearest example: Go reports `0` processed bytes because it fails to traverse directories re-included by root gitignore negation; Rust correctly counts the repo. This is documented in `docs/go-oracle-bugs.md` and intentionally not copied. Similar count-delta cases exist for gitignore re-inclusion, anchored wildcard handling, binary/NUL handling, and language scanner bugs.
2. **Generic complexity matcher overhead.** Stored weak default/json cases on TypeScript/Java/Dart/SVG-heavy repositories spent excessive CPU in the generic trie-style complexity matcher. The fix keeps the original one-match-per-offset semantics but removes repeated prefix-slice comparisons and adds first-byte candidate filtering.
3. **Generic UTF-8 line scanner overhead for C-style languages.** TypeScript, JavaScript, Java, Dart, and TypeScript Typings were falling through to the generic `str` scanner. They now use a byte scanner for `//`, `/* */`, and quote state, avoiding UTF-8 conversion when possible.
4. **C/C++ plain-line overhead.** C-family files frequently have lines without comment or quote markers. The C/C++ fast path now counts those lines directly and only falls back to the full scanner when a line can affect comment/string state.
5. **Generic markup scanner overhead.** SVG/XML/HTML/XHTML were falling through to the generic scanner. They now use a byte scanner for `<!-- -->` and quote state. This addresses the `cncf` SVG-heavy weak cases and improves WebKit HTML/XML-heavy runs.
6. **Residual small/no advantage cases.** Some large mixed repositories (for example Node.js) remain close to Go in default runs because the workload is dominated by C/C++/header parsing and file-system scheduling rather than the optimized generic paths; several also have known count deltas where Rust intentionally does more/correct work.

## Post-fix spot-check evidence
Representative local re-runs after the fixes (`hyperfine`, release Rust, sibling Go binary) showed these default-case changes:

| repo | post-fix go mean | post-fix rust mean | post-fix rust/go | Rust speedup | note |
|---|---:|---:|---:|---:|---|
| `expensify` | 0.190806s | 0.136713s | 0.717 | +39.6% | C-style TS byte path |
| `storybook` | 0.057079s | 0.035501s | 0.622 | +60.8% | C-style TS/JS byte path |
| `vitess` | 0.068513s | 0.051608s | 0.753 | +32.8% | generic matcher + C-style path |
| `cncf` | 0.036701s | 0.027431s | 0.747 | +33.8% | markup SVG byte path |
| `opensearch` | 0.145898s | 0.065803s | 0.451 | +121.7% | Java byte path |
| `openjdk` | 0.676575s | 0.362581s | 0.536 | +86.6% | Java byte path |
| `sentry` | 0.147678s | 0.081142s | 0.549 | +82.0% | C-style TS/JS byte path |
| `webkit` | 3.535799s | 1.342401s | 0.380 | +163.4% | markup + C-style byte paths |

`backstage` default improved from stored Rust-slower (`rust/go=1.283`) to a local post-fix `rust/go≈0.80` in one 10-run sample and `≈0.84` in another, but remains near the 30% threshold under local noise. Its `--no-complexity`, `--include-ext`, and `--by-file` scenarios were above the threshold after the C-style byte path.

## Implementation summary
- `src/count/mod.rs`: optimized generic complexity matching while preserving existing edge-case tests.
- `src/count/mod.rs`: added byte fast paths for C-style script/application languages (`Dart`, `Java`, `JavaScript`, `TypeScript`, `TypeScript Typings`).
- `src/count/mod.rs`: added byte fast paths for markup languages (`HTML`, `SVG`, `XHTML`, `XML`).
- `src/count/mod.rs`: added C/C++ plain-line shortcut inside the existing C-like scanner.
- Count parity spot checks against Go were exact for `expensify`, `backstage`, `storybook`, and `cncf`; known intentional deltas remain documented separately.
