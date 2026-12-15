#!/usr/bin/env bash
# Copies the files in shared/ into checkouts of the pipeline repos.
#   scripts/sync-shared.sh [--check] <parent-dir>
# <parent-dir> holds one checkout per repo (paper-pipeline, paperlock, proofback, overfull).
# --check changes nothing and exits 1 when a copy differs or is missing.
set -euo pipefail
check=0
[ "${1:-}" = "--check" ] && { check=1; shift; }
parent=${1:?usage: sync-shared.sh [--check] <parent-dir>}
here=$(cd "$(dirname "$0")/.." && pwd)
bad=0
while read -r src dest repos; do
  case "$src" in ''|'#'*) continue ;; esac
  for repo in $repos; do
    target="$parent/$repo/$dest"
    [ -d "$parent/$repo" ] || continue
    if ! cmp -s "$here/shared/$src" "$target"; then
      if [ "$check" = 1 ]; then echo "differs: $repo/$dest"; bad=1
      else mkdir -p "$(dirname "$target")"; cp "$here/shared/$src" "$target"; echo "updated: $repo/$dest"; fi
    fi
  done
done < "$here/shared/MANIFEST"
exit "$bad"
