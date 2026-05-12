# Performance iteration log — 2026-05-12

Scope starts from the post-`bench-all.py` state on 2026-05-12. The goal was to keep improving `scc-rust` performance against the sibling Go oracle while preserving externally observable behavior.

## Documentation consulted

Used Context7 for the Rust standard library documentation. Relevant points from the official `std::fs` docs:

- `std::fs::read_dir` yields `DirEntry` values and directory order is not stable, so deterministic user output must not rely on walker order.
- `DirEntry::file_type`/`DirEntry::metadata` are the relevant APIs for learning child file type/metadata during a directory walk.
- `DirEntry::metadata` can still be metadata work; avoid it unless a flag such as `--large-byte-count`/`--no-large` needs file length.

Source surfaced by Context7: <https://doc.rust-lang.org/stable/std/fs/fn.read_dir.html> and `std::fs::DirEntry` docs.

## Iteration 1 — enqueue files directly during directory traversal

### Hypothesis

The existing parallel walker discovered every directory child as a `WalkItem`. Regular files were pushed through the shared walker queue and later re-opened via `symlink_metadata` before being queued for file processing. For large trees this creates extra mutex/condvar traffic, `PathBuf` movement, and metadata syscalls.

### Change

`src/engine/mod.rs` now processes `read_dir` entries in-place:

- directories still become `WalkItem`s;
- regular files are filtered and appended to the local output vector immediately;
- symlink and `--no-large` paths keep metadata fallback behavior;
- ignore-file rules are still read once per directory and applied before enqueueing.

This keeps the shared walker queue focused on directories rather than all files.

### Verification against pre-iteration binary

Baseline binary: `/tmp/scc-rust-baseline/target/release/scc`, built from `HEAD` before this iteration.
Current binary: `target/release/scc` with this iteration.

Command shape:

```sh
hyperfine --warmup 2 --runs 5 \
  '/tmp/scc-rust-baseline/target/release/scc ...' \
  './target/release/scc ...'
```

Artifact: `/tmp/scc-rust-iteration-bench/hyperfine-20260512-213308/summary.json`

Result: geomean `current/baseline = 0.903` across 20 repo/case combinations.

Notable ratios:

| repo | case | current/baseline |
| --- | --- | ---: |
| cpython | default | 0.847 |
| cpython | no_complexity | 0.745 |
| cpython | json | 0.775 |
| linux | default | 0.935 |
| linux | no_complexity | 0.881 |
| linux | include_ext | 0.893 |
| valkey | default | 0.935 |
| valkey | json | 0.955 |

A noisy 5-run MinIO default result initially showed `1.121`; a follow-up 20-run targeted check showed the current binary faster:

```text
/tmp/scc-rust-baseline/target/release/scc benchmark_repos/minio: 12.8 ms ± 1.3 ms
./target/release/scc benchmark_repos/minio:                         11.5 ms ± 0.9 ms
```

## Final Go-oracle benchmark after this iteration

Command:

```sh
./scripts/bench-all.py --skip-build --warmup 5 --runs 7
```

Artifact: `benchmarks/results/hyperfine-20260512-213722/summary.json`

Summary:

- `GEOMEAN Rust/Go = 0.530`
- `ALL_RATIOS_BELOW_1 = true`
- worst ratio: `valkey include_ext = 0.911`

Top-line ratios:

| repo | default | -c | json | by-file | include-ext |
| --- | ---: | ---: | ---: | ---: | ---: |
| cpython | 0.872 | 0.663 | 0.836 | 0.177 | 0.833 |
| linux | 0.678 | 0.513 | 0.630 | 0.134 | 0.675 |
| minio | 0.770 | 0.564 | 0.693 | 0.152 | 0.657 |
| valkey | 0.900 | 0.769 | 0.757 | 0.153 | 0.911 |

## Quality gates

Passed after the code change:

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Also verified `./target/release/scc --languages` matches the Go oracle output byte-for-byte.

## Residual behavior notes

This iteration intentionally targeted walker overhead and did not attempt to change counting semantics. Existing benchmark-output residuals from earlier work remain the known parity caveat; `--languages` parity and Rust test coverage pass.
