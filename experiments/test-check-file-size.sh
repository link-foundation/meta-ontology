#!/usr/bin/env bash
set -euo pipefail

repo_dir=$(cd "$(dirname "$0")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
rustc --edition 2021 "$repo_dir/scripts/check-file-size.rs" -o "$work_dir/check-file-size"

cd "$work_dir"
git init -q
awk 'BEGIN { for (i = 0; i < 1000; i++) print "// line" }' > index.mjs
awk 'BEGIN { for (i = 0; i < 2501; i++) print "release entry" }' > CHANGELOG.md
cp CHANGELOG.md untracked.md
git add index.mjs CHANGELOG.md
./check-file-size

printf '// over the limit\n' >> index.mjs
cp CHANGELOG.md notes.md
git add notes.md
if ./check-file-size > results.log 2>&1; then
  printf 'The oversized files passed the check\n' >&2
  exit 1
fi
grep -Fqx '::error file=index.mjs::1001 lines (limit 1000)' results.log
grep -Fqx '::error file=notes.md::2501 lines (limit 2500)' results.log
