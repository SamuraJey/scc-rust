# scc-rust standalone notes

- Standalone repo was created from a history-preserving `git subtree split --prefix=scc-rust` of `/home/samuraj/Documents/code/scc`.
- Split head at migration time: `ea19be269347f7b9270d6e2b355a45955870ad0d`.
- Source monorepo head at split time included Rust formatter/LOCOMO parity commits through `d38d4b3`.
- Semantic oracle: sibling source repo `../scc`, built with `go build -ldflags="-s -w" -o ./scc`.
- Installed shell `scc` can be useful for rough comparison but may lag the repo language database.
- User explicitly prohibited MCP work; keep MCP out of implementation and agent tooling unless reversed.
- Last known parity state: repo-Go and Rust `--languages` exact at 364 entries; missing flag only `--mcp`.
- Last known performance state: Rust release faster on Linux JSON/include-ext benchmark slices, with ratios around 0.79x–0.85x vs Go/original.
