#!/usr/bin/env python3
"""Generate a self-contained HTML report for scc hyperfine result folders.

The report is intentionally dependency-free: it only uses Python's standard
library and emits CSS/HTML/SVG directly. It understands the summary shape
written by scripts/bench-all.py and can optionally compare two result folders.
"""

from __future__ import annotations

import argparse
import html
import json
import math
import statistics
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable


CASE_ORDER = ["default", "no_complexity", "json", "by_file", "include_ext"]


@dataclass(frozen=True)
class BenchCase:
    repo: str
    case: str
    go: float
    rust: float
    ratio: float
    go_mean: float
    rust_mean: float
    path: str

    @property
    def speedup_percent(self) -> float:
        return (1.0 / self.ratio - 1.0) * 100.0


@dataclass(frozen=True)
class RunData:
    root: Path
    created_at: str
    runs: int | None
    warmup: int | None
    go: str
    rust: str
    geomean: float | None
    cases: list[BenchCase]


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Generate a self-contained HTML report for scc hyperfine results."
    )
    parser.add_argument(
        "result_dir",
        type=Path,
        help="Hyperfine result directory containing summary.json",
    )
    parser.add_argument(
        "--compare",
        type=Path,
        help="Optional baseline result directory. The main result_dir is compared against it.",
    )
    parser.add_argument(
        "-o",
        "--output",
        type=Path,
        help="Output HTML file. Defaults to <result_dir>/report.html or compare-report.html.",
    )
    parser.add_argument(
        "--weak-threshold",
        type=float,
        default=0.70,
        help="Weak Rust advantage threshold as rust/go ratio (default: 0.70).",
    )
    parser.add_argument(
        "--raw-limit",
        type=int,
        default=12,
        help="How many repo/case raw timing boxplots to include (default: 12).",
    )
    return parser.parse_args()


def load_run(root: Path) -> RunData:
    summary_path = root / "summary.json"
    if not summary_path.exists():
        raise SystemExit(f"summary.json not found in {root}")
    data = json.loads(summary_path.read_text())
    cases = [
        BenchCase(
            repo=item["repo"],
            case=item["case"],
            go=float(item["go"]),
            rust=float(item["rust"]),
            ratio=float(item["ratio"]),
            go_mean=float(item.get("go_mean", item["go"])),
            rust_mean=float(item.get("rust_mean", item["rust"])),
            path=str(item.get("path", "")),
        )
        for item in data.get("results", [])
    ]
    return RunData(
        root=root,
        created_at=str(data.get("created_at", "")),
        runs=data.get("runs"),
        warmup=data.get("warmup"),
        go=str(data.get("go", "")),
        rust=str(data.get("rust", "")),
        geomean=float(data["geomean"]) if data.get("geomean") is not None else None,
        cases=cases,
    )


def esc(value: object) -> str:
    return html.escape(str(value), quote=True)


def fmt_seconds(value: float) -> str:
    if value < 0.001:
        return f"{value * 1_000_000:.1f}µs"
    if value < 1:
        return f"{value * 1000:.1f}ms"
    return f"{value:.3f}s"


def fmt_ratio(value: float) -> str:
    return f"{value:.3f}"


def fmt_speed(value: float) -> str:
    return f"{value:+.1f}%"


def geomean(values: Iterable[float]) -> float | None:
    values = [value for value in values if value > 0]
    if not values:
        return None
    return math.exp(sum(math.log(value) for value in values) / len(values))


def case_sort_key(case: BenchCase) -> tuple[str, int, str]:
    return (
        case.repo,
        CASE_ORDER.index(case.case) if case.case in CASE_ORDER else len(CASE_ORDER),
        case.case,
    )


def ratio_color(ratio: float) -> str:
    """Green when Rust is faster, red when Rust is slower."""
    if ratio <= 0.70:
        return "#166534"
    if ratio <= 1.0:
        # 0.70 -> green, 1.00 -> amber
        t = (ratio - 0.70) / 0.30
        return mix_hex("#16a34a", "#f59e0b", t)
    # 1.00 -> orange, >=2.00 -> red
    t = min((ratio - 1.0) / 1.0, 1.0)
    return mix_hex("#f97316", "#b91c1c", t)


def delta_color(delta: float) -> str:
    # Negative delta means current ratio decreased and Rust improved.
    if delta < -0.05:
        return "#166534"
    if delta > 0.05:
        return "#b91c1c"
    return "#64748b"


def mix_hex(a: str, b: str, t: float) -> str:
    t = max(0.0, min(1.0, t))
    ar, ag, ab = int(a[1:3], 16), int(a[3:5], 16), int(a[5:7], 16)
    br, bg, bb = int(b[1:3], 16), int(b[3:5], 16), int(b[5:7], 16)
    return f"#{round(ar + (br - ar) * t):02x}{round(ag + (bg - ag) * t):02x}{round(ab + (bb - ab) * t):02x}"


def page(title: str, body: str) -> str:
    return f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{esc(title)}</title>
  <style>
    :root {{
      color-scheme: dark;
      --bg: #0f172a;
      --panel: #111827;
      --panel2: #182235;
      --text: #e5e7eb;
      --muted: #94a3b8;
      --line: #334155;
      --green: #22c55e;
      --amber: #f59e0b;
      --red: #ef4444;
      --blue: #38bdf8;
    }}
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      background: radial-gradient(circle at top left, #172554 0, var(--bg) 35rem);
      color: var(--text);
      font: 14px/1.45 ui-sans-serif, system-ui, -apple-system, Segoe UI, sans-serif;
    }}
    main {{ max-width: 1440px; margin: 0 auto; padding: 28px; }}
    h1 {{ font-size: 34px; margin: 0 0 6px; letter-spacing: -0.03em; }}
    h2 {{ margin: 34px 0 12px; font-size: 22px; }}
    h3 {{ margin: 20px 0 8px; font-size: 16px; color: #bfdbfe; }}
    p {{ color: var(--muted); }}
    code {{ color: #bae6fd; }}
    .grid {{ display: grid; gap: 14px; }}
    .cards {{ grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); margin: 18px 0; }}
    .card {{
      background: linear-gradient(180deg, rgba(255,255,255,.04), rgba(255,255,255,.02));
      border: 1px solid var(--line);
      border-radius: 16px;
      padding: 16px;
      box-shadow: 0 10px 30px rgba(0,0,0,.18);
    }}
    .card .label {{ color: var(--muted); font-size: 12px; text-transform: uppercase; letter-spacing: .08em; }}
    .card .value {{ font-size: 26px; font-weight: 750; margin-top: 8px; }}
    table {{ width: 100%; border-collapse: collapse; background: rgba(15,23,42,.45); border-radius: 14px; overflow: hidden; }}
    th, td {{ padding: 8px 10px; border-bottom: 1px solid rgba(148,163,184,.18); text-align: right; white-space: nowrap; }}
    th {{ color: #cbd5e1; font-size: 12px; text-transform: uppercase; letter-spacing: .06em; background: rgba(15,23,42,.75); }}
    td:first-child, th:first-child {{ text-align: left; }}
    tr:hover td {{ background: rgba(56,189,248,.08); }}
    .panel {{ background: rgba(17,24,39,.72); border: 1px solid var(--line); border-radius: 18px; padding: 16px; margin: 16px 0; overflow: auto; }}
    .heatmap td {{ min-width: 88px; color: white; font-weight: 700; text-shadow: 0 1px 2px rgba(0,0,0,.45); }}
    .heatmap td small {{ display:block; color: rgba(255,255,255,.78); font-weight: 500; }}
    .barrow {{ display: grid; grid-template-columns: minmax(180px, 260px) 1fr 86px; gap: 10px; align-items: center; margin: 7px 0; }}
    .barlabel {{ overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #dbeafe; }}
    .bartrack {{ height: 16px; background: rgba(148,163,184,.18); border-radius: 999px; overflow: hidden; }}
    .bar {{ height: 100%; border-radius: 999px; }}
    .legend {{ display: flex; gap: 12px; align-items: center; flex-wrap: wrap; color: var(--muted); font-size: 12px; }}
    .swatch {{ display:inline-block; width: 12px; height: 12px; border-radius: 3px; vertical-align: -2px; margin-right: 5px; }}
    .muted {{ color: var(--muted); }}
    .good {{ color: var(--green); }}
    .bad {{ color: var(--red); }}
    .warn {{ color: var(--amber); }}
    svg text {{ fill: #cbd5e1; font-size: 11px; }}
    .boxplot {{ width: 100%; min-width: 520px; }}
  </style>
</head>
<body>
<main>
{body}
</main>
</body>
</html>
"""


def kpi_cards(run: RunData, threshold: float) -> str:
    weak = [case for case in run.cases if case.ratio >= threshold]
    repos = {case.repo for case in run.cases}
    cases = {case.case for case in run.cases}
    geo = run.geomean if run.geomean is not None else geomean(c.ratio for c in run.cases)
    geo_speed = (1.0 / geo - 1.0) * 100.0 if geo else 0.0
    return f"""
<div class="grid cards">
  <div class="card"><div class="label">Repo/case results</div><div class="value">{len(run.cases)}</div></div>
  <div class="card"><div class="label">Repositories</div><div class="value">{len(repos)}</div></div>
  <div class="card"><div class="label">Scenarios</div><div class="value">{len(cases)}</div></div>
  <div class="card"><div class="label">Weak cases ≥ {threshold:.2f}</div><div class="value {'bad' if weak else 'good'}">{len(weak)}</div></div>
  <div class="card"><div class="label">Geomean rust/go</div><div class="value">{fmt_ratio(geo or 0)}</div></div>
  <div class="card"><div class="label">Geomean Rust speedup</div><div class="value {'good' if geo_speed > 0 else 'bad'}">{fmt_speed(geo_speed)}</div></div>
</div>
"""


def heatmap(run: RunData) -> str:
    repos = sorted({case.repo for case in run.cases})
    cases = sorted(
        {case.case for case in run.cases},
        key=lambda c: CASE_ORDER.index(c) if c in CASE_ORDER else len(CASE_ORDER),
    )
    by_key = {(case.repo, case.case): case for case in run.cases}
    rows = []
    for repo in repos:
        cells = [f"<th>{esc(repo)}</th>"]
        for case_name in cases:
            case = by_key.get((repo, case_name))
            if case is None:
                cells.append("<td></td>")
                continue
            color = ratio_color(case.ratio)
            cells.append(
                f'<td style="background:{color}" title="{esc(repo)} / {esc(case_name)}">'
                f"{fmt_ratio(case.ratio)}<small>{fmt_speed(case.speedup_percent)}</small></td>"
            )
        rows.append("<tr>" + "".join(cells) + "</tr>")
    header = "<tr><th>repo</th>" + "".join(f"<th>{esc(c)}</th>" for c in cases) + "</tr>"
    return f"""
<section class="panel">
  <h2>Heatmap: rust/go ratio by repository and scenario</h2>
  <div class="legend">
    <span><span class="swatch" style="background:#166534"></span>Rust ≥30% faster</span>
    <span><span class="swatch" style="background:#f59e0b"></span>small Rust advantage</span>
    <span><span class="swatch" style="background:#b91c1c"></span>Rust slower</span>
  </div>
  <table class="heatmap">{header}{''.join(rows)}</table>
</section>
"""


def bars(title: str, cases: list[BenchCase], mode: str) -> str:
    if not cases:
        return ""
    if mode == "weak":
        values = [max(0.0, case.ratio - 1.0) for case in cases]
        max_value = max(values) or 1.0
        color_fn = lambda case: ratio_color(case.ratio)
        value_fn = lambda case: f"{fmt_ratio(case.ratio)} ({fmt_speed(case.speedup_percent)})"
        width_fn = lambda case: max(3, (max(0.0, case.ratio - 1.0) / max_value) * 100)
    else:
        values = [case.speedup_percent for case in cases]
        max_value = max(values) or 1.0
        color_fn = lambda _case: "#22c55e"
        value_fn = lambda case: fmt_speed(case.speedup_percent)
        width_fn = lambda case: max(3, (case.speedup_percent / max_value) * 100)
    rows = []
    for case in cases:
        label = f"{case.repo} / {case.case}"
        rows.append(
            '<div class="barrow">'
            f'<div class="barlabel" title="{esc(label)}">{esc(label)}</div>'
            '<div class="bartrack">'
            f'<div class="bar" style="width:{width_fn(case):.1f}%; background:{color_fn(case)}"></div>'
            "</div>"
            f"<div>{esc(value_fn(case))}</div>"
            "</div>"
        )
    return f'<section class="panel"><h2>{esc(title)}</h2>{"".join(rows)}</section>'


def top_tables(run: RunData, threshold: float) -> str:
    weak = sorted([c for c in run.cases if c.ratio >= threshold], key=lambda c: c.ratio, reverse=True)
    fastest = sorted(run.cases, key=lambda c: c.speedup_percent, reverse=True)
    return (
        bars("Top weak / Rust-slower cases", weak[:25], "weak")
        + bars("Top Rust advantages", fastest[:25], "fast")
        + table_cases("Weak cases table", weak[:80])
    )


def table_cases(title: str, cases: list[BenchCase]) -> str:
    rows = []
    for case in cases:
        cls = "bad" if case.ratio >= 1.0 else "warn" if case.ratio >= 0.70 else "good"
        rows.append(
            "<tr>"
            f"<td>{esc(case.repo)}</td>"
            f"<td>{esc(case.case)}</td>"
            f"<td>{fmt_seconds(case.go_mean)}</td>"
            f"<td>{fmt_seconds(case.rust_mean)}</td>"
            f'<td class="{cls}">{fmt_ratio(case.ratio)}</td>'
            f'<td class="{cls}">{fmt_speed(case.speedup_percent)}</td>'
            "</tr>"
        )
    return f"""
<section class="panel">
  <h2>{esc(title)}</h2>
  <table>
    <tr><th>repo</th><th>case</th><th>Go mean</th><th>Rust mean</th><th>rust/go</th><th>Rust speedup</th></tr>
    {''.join(rows)}
  </table>
</section>
"""


def raw_times_for(case: BenchCase, root: Path) -> tuple[list[float], list[float]] | None:
    path = Path(case.path)
    if not path.exists():
        path = root / f"{case.repo}-{case.case}.json"
    if not path.exists():
        return None
    try:
        results = json.loads(path.read_text()).get("results", [])
    except json.JSONDecodeError:
        return None
    if len(results) < 2:
        return None
    return list(map(float, results[0].get("times", []))), list(map(float, results[1].get("times", [])))


def boxplot_section(run: RunData, threshold: float, limit: int) -> str:
    selected = sorted(
        [case for case in run.cases if case.ratio >= threshold],
        key=lambda case: case.ratio,
        reverse=True,
    )[:limit]
    plots = []
    for case in selected:
        times = raw_times_for(case, run.root)
        if not times:
            continue
        go_times, rust_times = times
        if not go_times or not rust_times:
            continue
        plots.append(boxplot_svg(case, go_times, rust_times))
    if not plots:
        return ""
    return f"""
<section class="panel">
  <h2>Raw timing distributions for weakest cases</h2>
  <p>Each line uses per-run timings from the corresponding hyperfine JSON file.</p>
  {''.join(plots)}
</section>
"""


def five_number(values: list[float]) -> tuple[float, float, float, float, float]:
    values = sorted(values)
    if len(values) == 1:
        return values[0], values[0], values[0], values[0], values[0]
    q = statistics.quantiles(values, n=4, method="inclusive")
    return values[0], q[0], statistics.median(values), q[2], values[-1]


def boxplot_svg(case: BenchCase, go_times: list[float], rust_times: list[float]) -> str:
    width = 900
    height = 92
    label_w = 185
    right_pad = 18
    plot_w = width - label_w - right_pad
    all_values = go_times + rust_times
    lo = min(all_values)
    hi = max(all_values)
    if hi <= lo:
        hi = lo + 1e-9

    def x(value: float) -> float:
        return label_w + ((value - lo) / (hi - lo)) * plot_w

    def draw(values: list[float], y: int, color: str, name: str) -> str:
        mn, q1, med, q3, mx = five_number(values)
        return (
            f'<text x="0" y="{y + 4}">{esc(name)}</text>'
            f'<line x1="{x(mn):.1f}" x2="{x(mx):.1f}" y1="{y}" y2="{y}" stroke="{color}" stroke-width="2"/>'
            f'<rect x="{x(q1):.1f}" y="{y - 8}" width="{max(1, x(q3) - x(q1)):.1f}" height="16" fill="{color}" opacity=".32" stroke="{color}"/>'
            f'<line x1="{x(med):.1f}" x2="{x(med):.1f}" y1="{y - 10}" y2="{y + 10}" stroke="{color}" stroke-width="3"/>'
            f'<text x="{x(mx) + 5:.1f}" y="{y + 4}">{fmt_seconds(statistics.mean(values))}</text>'
        )

    title = f"{case.repo} / {case.case} · rust/go {fmt_ratio(case.ratio)} · speedup {fmt_speed(case.speedup_percent)}"
    return f"""
<h3>{esc(title)}</h3>
<svg class="boxplot" viewBox="0 0 {width} {height}" role="img" aria-label="{esc(title)}">
  <line x1="{label_w}" x2="{width-right_pad}" y1="12" y2="12" stroke="#334155"/>
  <text x="{label_w}" y="10">{fmt_seconds(lo)}</text>
  <text x="{width-120}" y="10">{fmt_seconds(hi)}</text>
  {draw(go_times, 38, "#f97316", "Go")}
  {draw(rust_times, 68, "#22c55e", "Rust")}
</svg>
"""


def compare_section(current: RunData, baseline: RunData) -> str:
    current_by_key = {(case.repo, case.case): case for case in current.cases}
    baseline_by_key = {(case.repo, case.case): case for case in baseline.cases}
    shared_keys = sorted(set(current_by_key) & set(baseline_by_key))
    if not shared_keys:
        return ""
    rows = []
    deltas = []
    for key in shared_keys:
        cur = current_by_key[key]
        base = baseline_by_key[key]
        delta = cur.ratio - base.ratio
        deltas.append((delta, cur, base))
    improved = sorted(deltas, key=lambda item: item[0])[:25]
    regressed = sorted(deltas, key=lambda item: item[0], reverse=True)[:25]
    for delta, cur, base in sorted(deltas, key=lambda item: abs(item[0]), reverse=True)[:120]:
        rows.append(
            "<tr>"
            f"<td>{esc(cur.repo)}</td><td>{esc(cur.case)}</td>"
            f"<td>{fmt_ratio(base.ratio)}</td><td>{fmt_ratio(cur.ratio)}</td>"
            f'<td style="color:{delta_color(delta)}">{delta:+.3f}</td>'
            f'<td style="color:{delta_color(delta)}">{fmt_speed(cur.speedup_percent - base.speedup_percent)}</td>'
            "</tr>"
        )

    return f"""
<section class="panel">
  <h2>Compare runs: {esc(current.root.name)} vs {esc(baseline.root.name)}</h2>
  <p>Negative ratio delta means the current run improved relative to baseline.</p>
  <div class="grid cards">
    <div class="card"><div class="label">Shared repo/cases</div><div class="value">{len(shared_keys)}</div></div>
    <div class="card"><div class="label">Improved cases</div><div class="value good">{sum(1 for d, _, _ in deltas if d < 0)}</div></div>
    <div class="card"><div class="label">Regressed cases</div><div class="value bad">{sum(1 for d, _, _ in deltas if d > 0)}</div></div>
    <div class="card"><div class="label">Median ratio delta</div><div class="value">{statistics.median(d for d, _, _ in deltas):+.3f}</div></div>
  </div>
  {compare_bars('Most improved ratio deltas', improved)}
  {compare_bars('Largest ratio regressions', regressed)}
  <h3>Largest absolute deltas</h3>
  <table>
    <tr><th>repo</th><th>case</th><th>baseline rust/go</th><th>current rust/go</th><th>ratio delta</th><th>speedup delta</th></tr>
    {''.join(rows)}
  </table>
</section>
"""


def compare_bars(title: str, rows: list[tuple[float, BenchCase, BenchCase]]) -> str:
    if not rows:
        return ""
    max_abs = max(abs(delta) for delta, _, _ in rows) or 1.0
    items = []
    for delta, cur, _base in rows:
        label = f"{cur.repo} / {cur.case}"
        color = delta_color(delta)
        items.append(
            '<div class="barrow">'
            f'<div class="barlabel" title="{esc(label)}">{esc(label)}</div>'
            '<div class="bartrack">'
            f'<div class="bar" style="width:{max(3, abs(delta) / max_abs * 100):.1f}%; background:{color}"></div>'
            "</div>"
            f'<div style="color:{color}">{delta:+.3f}</div>'
            "</div>"
        )
    return f"<h3>{esc(title)}</h3>{''.join(items)}"


def render(run: RunData, baseline: RunData | None, threshold: float, raw_limit: int) -> str:
    subtitle = (
        f"<p>Source: <code>{esc(run.root)}</code>. "
        f"Created: <code>{esc(run.created_at)}</code>. "
        f"Runs: <code>{esc(run.runs)}</code>, warmup: <code>{esc(run.warmup)}</code>.</p>"
    )
    body = (
        f"<h1>scc hyperfine report</h1>{subtitle}"
        + kpi_cards(run, threshold)
        + heatmap(run)
        + top_tables(run, threshold)
        + boxplot_section(run, threshold, raw_limit)
    )
    if baseline:
        body += compare_section(run, baseline)
    return page("scc hyperfine report", body)


def main() -> None:
    args = parse_args()
    run = load_run(args.result_dir)
    baseline = load_run(args.compare) if args.compare else None
    output = args.output
    if output is None:
        output = args.result_dir / ("compare-report.html" if baseline else "report.html")
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(render(run, baseline, args.weak_threshold, args.raw_limit))
    print(output)


if __name__ == "__main__":
    main()
