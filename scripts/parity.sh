#!/usr/bin/env bash
set -euo pipefail
case_name="${1:-smoke}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
go_bin="$root/scc"
rust_bin="$root/scc-rust/target/release/scc"
if [[ ! -x "$go_bin" ]]; then (cd "$root" && go build -ldflags='-s -w' -o ./scc); fi
if [[ ! -x "$rust_bin" ]]; then cargo build --manifest-path "$root/scc-rust/Cargo.toml" --release; fi
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$work/fixtures"
printf 'package main\n\n// comment\nfunc main(){\n if true {}\n}\n' > "$work/fixtures/main.go"
printf 'fn main() { println!("hi"); }\n' > "$work/fixtures/main.rs"
run_pair() {
  local name="$1"; shift
  "$go_bin" "$@" >"$work/$name.go.out" 2>"$work/$name.go.err" || echo $? >"$work/$name.go.status"
  "$rust_bin" "$@" >"$work/$name.rust.out" 2>"$work/$name.rust.err" || echo $? >"$work/$name.rust.status"
  printf '%-24s go_status=%s rust_status=%s\n' "$name" "$(cat "$work/$name.go.status" 2>/dev/null || echo 0)" "$(cat "$work/$name.rust.status" 2>/dev/null || echo 0)"
}
case "$case_name" in
  --case) shift; exec "$0" "${1:-smoke}" ;;
  smoke|cli) run_pair help --help; run_pair version --version; run_pair json --format json "$work/fixtures" ;;
  formatters) for f in tabular wide json json2 csv csv-stream cloc-yaml cloc-yml html html-table sql sql-insert openmetrics; do run_pair "fmt-$f" --ci -f "$f" "$work/fixtures"; done ;;
  ignore-paths) printf '*.rs\n' > "$work/fixtures/.sccignore"; run_pair include-go --include-ext go "$work/fixtures" ;;
  *) echo "unknown case: $case_name" >&2; exit 2 ;;
esac
