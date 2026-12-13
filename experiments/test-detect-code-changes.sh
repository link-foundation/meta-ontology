#!/usr/bin/env bash
set -euo pipefail

repo_dir=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
rustc --edition 2021 "$repo_dir/scripts/detect-code-changes.rs" -o "$work/detect"

cd "$work"
git init -qb main
git config user.email test@example.com
git config user.name Test
mkdir -p rust/src js scripts
printf 'fn main() {}\n' > rust/src/main.rs
printf '# Documentation\n' > README.md
git add .
git commit -qm base
base=$(git rev-parse HEAD)
git switch -qc pr
printf 'fn changed() {}\n' >> rust/src/main.rs
git commit -qam 'Change Rust'
verified=$(git rev-parse HEAD)
printf '\nText.\n' >> README.md
git commit -qam 'Change docs'
git switch -q main
git merge -q --no-ff pr -m 'Synthetic merge'

check() {
  local expected=$1
  shift
  env -u GITHUB_OUTPUT "$@" "$work/detect" > "$work/result"
  grep -Fqx "$expected" "$work/result"
}

check runtime-changed=false DIFF_BASE="$verified" PR_BASE="$base"
check words-changed=true DIFF_BASE="$verified" PR_BASE="$base"
check any-code-changed=true DIFF_BASE="$verified" PR_BASE="$base"
check runtime-changed=true DIFF_BASE= PR_BASE="$base"
check runtime-changed=true DIFF_BASE= PR_BASE=
check runtime-changed=false DIFF_BASE=HEAD PR_BASE=
check any-code-changed=false DIFF_BASE=HEAD PR_BASE=

git rm -q rust/src/main.rs
printf '# tool\n' > 'scripts/lint helper.py'
git add scripts
git commit -qm 'Delete source and add tooling'
check tooling-changed=true DIFF_BASE=HEAD^ PR_BASE=
check rust-changed=true DIFF_BASE=HEAD^ PR_BASE=
if DIFF_BASE=missing "$work/detect" > "$work/result" 2>&1; then
  echo 'Invalid comparison unexpectedly passed' >&2
  exit 1
fi
echo 'Change selection passed for full, incremental, empty, missing and deleted paths'
