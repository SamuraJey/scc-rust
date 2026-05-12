#!/usr/bin/env python3
"""Run the full scc-rust Hyperfine benchmark suite.

The script is intentionally standalone-repo friendly: run it from this repo root
or by path, and it will discover every immediate directory under
`benchmark_repos/`.
"""

from __future__ import annotations

import argparse
import collections
import json
import math
import os
import shlex
import shutil
import subprocess
import sys
import time
from pathlib import Path


KNOWN_INCLUDE_EXTS = {
    "cpython": "py,c,h",
    "linux": "c,h",
    "minio": "go",
    "valkey": "c,h",
}

DEFAULT_CASES = ("default", "no_complexity", "json", "by_file", "include_ext")
CASE_FLAGS = {
    "default": (),
    "no_complexity": ("-c",),
    "json": ("--format", "json"),
    "by_file": ("--by-file",),
}


def repo_root() -> Path:
    return Path(__file__).resolve().parents[1]


def parse_args() -> argparse.Namespace:
    root = repo_root()
    parser = argparse.ArgumentParser(
        description="Benchmark ../scc/scc against target/release/scc for all benchmark_repos/* directories.",
        formatter_class=argparse.ArgumentDefaultsHelpFormatter,
    )
    parser.add_argument("--repos-dir", type=Path, default=root / "benchmark_repos")
    parser.add_argument("--results-dir", type=Path, default=root / "benchmarks/results")
    parser.add_argument("--go-root", type=Path, default=root / "../scc")
    parser.add_argument("--go-bin", type=Path, default=root / "../scc/scc")
    parser.add_argument("--rust-bin", type=Path, default=root / "target/release/scc")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--warmup", type=int, default=3)
    parser.add_argument(
        "--repo",
        action="append",
        help="Only run the named benchmark repo. Can be passed multiple times.",
    )
    parser.add_argument(
        "--case",
        choices=DEFAULT_CASES,
        action="append",
        help="Only run the named case. Can be passed multiple times.",
    )
    parser.add_argument(
        "--include-ext",
        action="append",
        default=[],
        metavar="REPO=EXT[,EXT...]",
        help="Override include-ext values for a repo.",
    )
    parser.add_argument(
        "--no-infer-include-ext",
        action="store_true",
        help="Skip include_ext for repos without an explicit/default extension mapping.",
    )
    parser.add_argument(
        "--skip-build", action="store_true", help="Do not build Go or Rust binaries."
    )
    parser.add_argument(
        "--no-go-build", action="store_true", help="Do not rebuild the Go oracle."
    )
    parser.add_argument(
        "--no-rust-build",
        action="store_true",
        help="Do not rebuild the Rust release binary.",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Print commands without running benchmarks.",
    )
    return parser.parse_args()


def resolve(path: Path) -> Path:
    return path.expanduser().resolve()


def parse_include_ext_overrides(values: list[str]) -> dict[str, str]:
    overrides = {}
    for value in values:
        if "=" not in value:
            raise SystemExit(f"--include-ext must look like REPO=ext,ext: {value!r}")
        repo, extensions = value.split("=", 1)
        repo = repo.strip()
        extensions = ",".join(
            ext.strip().lstrip(".") for ext in extensions.split(",") if ext.strip()
        )
        if not repo or not extensions:
            raise SystemExit(f"--include-ext must look like REPO=ext,ext: {value!r}")
        overrides[repo] = extensions
    return overrides


def discover_repos(repos_dir: Path, selected: list[str] | None) -> list[Path]:
    if not repos_dir.is_dir():
        raise SystemExit(f"benchmark repos directory not found: {repos_dir}")

    repos = sorted(path for path in repos_dir.iterdir() if path.is_dir())
    if selected:
        wanted = set(selected)
        by_name = {path.name: path for path in repos}
        missing = sorted(wanted - set(by_name))
        if missing:
            raise SystemExit(
                f"requested repo(s) not found under {repos_dir}: {', '.join(missing)}"
            )
        repos = [by_name[name] for name in selected]

    if not repos:
        raise SystemExit(f"no benchmark repos found under {repos_dir}")
    return repos


def infer_include_ext(repo: Path) -> str | None:
    counts: collections.Counter[str] = collections.Counter()
    ignored_dirs = {".git", ".hg", ".svn", "node_modules", "target", "vendor"}

    for dirpath, dirnames, filenames in os.walk(repo):
        dirnames[:] = [name for name in dirnames if name not in ignored_dirs]
        for filename in filenames:
            if filename.startswith("."):
                continue
            suffixes = Path(filename).suffixes
            if not suffixes:
                continue
            ext = suffixes[-1].lstrip(".").lower()
            if ext:
                counts[ext] += 1

    if not counts:
        return None

    return ",".join(ext for ext, _ in counts.most_common(3))


def run(command: list[str], cwd: Path | None = None) -> None:
    print("+", shlex.join(command), flush=True)
    subprocess.run(command, cwd=cwd, check=True)


def command_string(binary: Path, flags: tuple[str, ...], repo: Path) -> str:
    return shlex.join([str(binary), *flags, str(repo)])


def build_binaries(args: argparse.Namespace, root: Path) -> None:
    if args.skip_build:
        return
    if not args.no_go_build:
        go_root = resolve(args.go_root)
        if not go_root.is_dir():
            raise SystemExit(f"Go oracle repo not found: {go_root}")
        run(["go", "build", "-ldflags=-s -w", "-o", "./scc"], cwd=go_root)
    if not args.no_rust_build:
        run(["cargo", "build", "--release"], cwd=root)


def main() -> int:
    args = parse_args()
    root = repo_root()

    if shutil.which("hyperfine") is None:
        raise SystemExit("hyperfine is required: install it, then re-run this script.")

    repos_dir = resolve(args.repos_dir)
    results_dir = resolve(args.results_dir)
    go_bin = resolve(args.go_bin)
    rust_bin = resolve(args.rust_bin)
    cases = tuple(args.case or DEFAULT_CASES)
    overrides = parse_include_ext_overrides(args.include_ext)

    repos = discover_repos(repos_dir, args.repo)
    build_binaries(args, root)

    if not go_bin.exists():
        raise SystemExit(f"Go oracle binary not found: {go_bin}")
    if not rust_bin.exists():
        raise SystemExit(f"Rust release binary not found: {rust_bin}")

    outdir = results_dir / ("hyperfine-" + time.strftime("%Y%m%d-%H%M%S"))
    if not args.dry_run:
        outdir.mkdir(parents=True, exist_ok=True)

    results = []
    skipped = []

    for repo in repos:
        include_ext = overrides.get(repo.name) or KNOWN_INCLUDE_EXTS.get(repo.name)
        if include_ext is None and not args.no_infer_include_ext:
            include_ext = infer_include_ext(repo)

        for case in cases:
            if case == "include_ext":
                if not include_ext:
                    skipped.append(
                        {
                            "repo": repo.name,
                            "case": case,
                            "reason": "no include-ext mapping",
                        }
                    )
                    print(f"SKIP {repo.name} {case}: no include-ext mapping")
                    continue
                flags = ("--include-ext", include_ext)
            else:
                flags = CASE_FLAGS[case]

            export = outdir / f"{repo.name}-{case}.json"
            go_command = command_string(go_bin, flags, repo)
            rust_command = command_string(rust_bin, flags, repo)
            hyperfine = [
                "hyperfine",
                "--warmup",
                str(args.warmup),
                "--runs",
                str(args.runs),
                "--export-json",
                str(export),
                go_command,
                rust_command,
            ]

            print(f"== {repo.name} {case} ==", flush=True)
            if args.dry_run:
                print("+", shlex.join(hyperfine))
                continue

            subprocess.run(hyperfine, check=True)
            data = json.loads(export.read_text(encoding="utf-8"))["results"]
            go_result, rust_result = data[0], data[1]
            go_median = go_result["median"]
            rust_median = rust_result["median"]
            results.append(
                {
                    "repo": repo.name,
                    "case": case,
                    "go": go_median,
                    "rust": rust_median,
                    "ratio": rust_median / go_median,
                    "go_mean": go_result["mean"],
                    "rust_mean": rust_result["mean"],
                    "path": str(export),
                }
            )

    if args.dry_run:
        return 0

    if not results:
        raise SystemExit("no benchmark cases were run")

    geomean = math.exp(sum(math.log(row["ratio"]) for row in results) / len(results))
    summary = {
        "created_at": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "go": str(go_bin),
        "rust": str(rust_bin),
        "repos_dir": str(repos_dir),
        "runs": args.runs,
        "warmup": args.warmup,
        "results": results,
        "skipped": skipped,
        "geomean": geomean,
        "all_ratios_below_1": all(row["ratio"] < 1.0 for row in results),
    }

    summary_path = outdir / "summary.json"
    latest_path = results_dir / "latest-summary.json"
    summary_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    latest_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")

    print(f"SUMMARY {summary_path}")
    print(f"LATEST  {latest_path}")
    print("GEOMEAN", f"{geomean:.3f}")
    print("ALL_RATIOS_BELOW_1", summary["all_ratios_below_1"])
    for row in results:
        print(
            f"{row['repo']:16} {row['case']:13} "
            f"ratio={row['ratio']:.3f} go={row['go']:.6f}s rust={row['rust']:.6f}s"
        )
    if skipped:
        print("SKIPPED", json.dumps(skipped, ensure_ascii=False))

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
