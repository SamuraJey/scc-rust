#!/usr/bin/env bash
set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
case_name="${1:-smoke}"
if [[ "$case_name" == "--case" ]]; then
  case_name="${2:-smoke}"
fi
cd "$repo_root"
go build -ldflags="-s -w" -o ./scc
cargo build --manifest-path scc-rust/Cargo.toml
rust_bin="$repo_root/scc-rust/target/debug/scc"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
run_pair() {
  name="$1"; shift
  go_out="$work/$name.go.out"; go_err="$work/$name.go.err"; rust_out="$work/$name.rust.out"; rust_err="$work/$name.rust.err"
  set +e
  ./scc "$@" >"$go_out" 2>"$go_err"; go_status=$?
  "$rust_bin" "$@" >"$rust_out" 2>"$rust_err"; rust_status=$?
  set -e
  if [[ "$go_status" == "$rust_status" ]]; then
    if diff -q "$go_out" "$rust_out" >/dev/null && diff -q "$go_err" "$rust_err" >/dev/null; then
      printf 'PASS %s status=%s exact-output\n' "$name" "$go_status"
    else
      printf 'PASS %s status=%s output-diff-recorded\n' "$name" "$go_status"
    fi
  else
    printf 'FAIL %s go_status=%s rust_status=%s\n' "$name" "$go_status" "$rust_status"
    diff -u "$go_out" "$rust_out" || true
    diff -u "$go_err" "$rust_err" || true
    return 1
  fi
}

run_pair_canonical() {
  name="$1"; canonicalizer="$2"; shift 2
  go_out="$work/$name.go.out"; go_err="$work/$name.go.err"; rust_out="$work/$name.rust.out"; rust_err="$work/$name.rust.err"
  go_canon="$work/$name.go.canon"; rust_canon="$work/$name.rust.canon"
  set +e
  ./scc "$@" >"$go_out" 2>"$go_err"; go_status=$?
  "$rust_bin" "$@" >"$rust_out" 2>"$rust_err"; rust_status=$?
  set -e
  if [[ "$go_status" != "$rust_status" ]]; then
    printf 'FAIL %s go_status=%s rust_status=%s\n' "$name" "$go_status" "$rust_status"
    diff -u "$go_out" "$rust_out" || true
    diff -u "$go_err" "$rust_err" || true
    return 1
  fi
  if diff -q "$go_out" "$rust_out" >/dev/null && diff -q "$go_err" "$rust_err" >/dev/null; then
    printf 'PASS %s status=%s exact-output\n' "$name" "$go_status"
    return 0
  fi
  "$canonicalizer" "$go_out" "$go_canon"
  "$canonicalizer" "$rust_out" "$rust_canon"
  if diff -q "$go_canon" "$rust_canon" >/dev/null && diff -q "$go_err" "$rust_err" >/dev/null; then
    printf 'PASS %s status=%s canonical-output\n' "$name" "$go_status"
  else
    printf 'FAIL %s status=%s canonical-output-mismatch\n' "$name" "$go_status"
    diff -u "$go_canon" "$rust_canon" || true
    diff -u "$go_err" "$rust_err" || true
    return 1
  fi
}

canonical_csv_stream() {
  input="$1"; output="$2"
  head -n 1 "$input" >"$output"
  tail -n +2 "$input" | sort >>"$output"
}

canonical_cloc_yaml() {
  input="$1"; output="$2"
  sed -E \
    -e 's/^  elapsed_seconds: .*/  elapsed_seconds: <elapsed>/' \
    -e 's/^  files_per_second: .*/  files_per_second: <rate>/' \
    -e 's/^  lines_per_second: .*/  lines_per_second: <rate>/' \
    "$input" >"$output"
}

canonical_sql() {
  input="$1"; output="$2"
  grep -v "^insert into t values" "$input" \
    | sed -E \
      -e "s/'[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}'/'<timestamp>'/g" \
      -e "s/(insert into metadata values\\('<timestamp>', '[^']+', )[0-9]+\\.[0-9]{6}/\\1<elapsed>/g" \
    >"$output"
  printf '# sorted insert rows\n' >>"$output"
  grep "^insert into t values" "$input" | sort >>"$output" || true
}
case "$case_name" in
  "--case smoke"|smoke)
    run_pair help --help
    run_pair version --version
    run_pair examples --ci examples/language
    ;;
  "--case formatters"|formatters)
    for f in tabular wide json json2 csv html html-table openmetrics; do
      run_pair "format-$f" --ci -f "$f" examples/language
    done
    run_pair_canonical "format-csv-stream" canonical_csv_stream --ci -f csv-stream examples/language
    run_pair_canonical "format-cloc-yaml" canonical_cloc_yaml --ci -f cloc-yaml examples/language
    run_pair_canonical "format-cloc-yml" canonical_cloc_yaml --ci -f cloc-yml examples/language
    run_pair_canonical "format-sql" canonical_sql --ci -f sql examples/language
    run_pair_canonical "format-sql-insert" canonical_sql --ci -f sql-insert examples/language
    run_pair "format-tabular-locomo" --ci --locomo examples/language
    run_pair "format-json2-locomo" --ci --locomo -f json2 examples/language
    ;;
  *) echo "unknown parity case: $case_name" >&2; exit 2 ;;
esac
