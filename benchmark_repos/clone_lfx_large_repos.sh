#!/usr/bin/env bash
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
manifest="$root/lfx_large_repos.tsv"
log="$root/clone_lfx_large_repos.log"

mkdir -p "$root"
touch "$log"

while IFS=$'\t' read -r name dir url notes; do
  if [[ "$name" == "name" || -z "$name" ]]; then
    continue
  fi

  target="$root/$dir"
  if [[ -d "$target/.git" ]]; then
    printf '[skip] %s -> %s already exists\n' "$name" "$target" | tee -a "$log"
    continue
  fi
  if [[ -e "$target" ]]; then
    printf '[skip] %s -> %s exists but is not a git repo\n' "$name" "$target" | tee -a "$log"
    continue
  fi

  printf '[clone] %s -> %s\n' "$name" "$target" | tee -a "$log"
  if git clone --depth 1 "$url" "$target" 2>&1 | tee -a "$log"; then
    printf '[ok] %s\n' "$name" | tee -a "$log"
  else
    status=$?
    printf '[fail] %s exit=%s\n' "$name" "$status" | tee -a "$log"
  fi
done < "$manifest"
