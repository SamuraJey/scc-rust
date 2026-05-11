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
case "$case_name" in
  "--case smoke"|smoke)
    run_pair help --help
    run_pair version --version
    run_pair examples --ci examples/language
    ;;
  "--case formatters"|formatters)
    for f in tabular wide json json2 csv csv-stream cloc-yaml cloc-yml html html-table sql sql-insert openmetrics; do
      run_pair "format-$f" --ci -f "$f" examples/language
    done
    run_pair "format-tabular-locomo" --ci --locomo examples/language
    run_pair "format-json2-locomo" --ci --locomo -f json2 examples/language
    ;;
  *) echo "unknown parity case: $case_name" >&2; exit 2 ;;
esac
