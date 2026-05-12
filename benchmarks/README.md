# scc-rust benchmark evidence

Run the standalone all-repo Hyperfine gate from this repository root:

```sh
./scripts/bench-all.py
```

The script:

- discovers every immediate directory under `benchmark_repos/`;
- rebuilds the sibling Go oracle at `../scc/scc`;
- rebuilds `target/release/scc`;
- runs `default`, `-c`, `--format json`, `--by-file`, and `--include-ext`;
- writes per-case Hyperfine JSON plus `summary.json` under
  `benchmarks/results/hyperfine-YYYYmmdd-HHMMSS/`;
- updates `benchmarks/results/latest-summary.json`.

Useful variants:

```sh
# Do not rebuild binaries, just benchmark the existing ones.
./scripts/bench-all.py --skip-build

# Run one repo/case while iterating.
./scripts/bench-all.py --skip-build --repo valkey --case json

# Override include-ext for a repo.
./scripts/bench-all.py --include-ext myrepo=rs,toml
```

The older `scripts/bench-linux.sh` is a historical monorepo-oriented helper.
