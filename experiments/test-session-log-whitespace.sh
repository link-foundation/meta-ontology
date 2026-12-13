#!/usr/bin/env bash
set -euo pipefail

attributes="$(git rev-parse --show-toplevel)/.gitattributes"
fixture=$(mktemp -d)
trap 'rm -rf "$fixture"' EXIT

git -C "$fixture" init -q
cd "$fixture"
session=dev/log/issues/1/pulls/2/sessions/test-session
mkdir -p "$session" scripts
printf 'subprocess output \n' > "$session/solve.log"
git add "$session/solve.log"

# Reproduce the original failure against a tree that lacks the attribute.
if output=$(git diff --cached --check) || [[ $output != *"$session/solve.log:1: trailing whitespace."* ]]; then
  echo "Expected Git to flag the transcript without the attribute" >&2
  exit 1
fi

cp "$attributes" .gitattributes
git add .gitattributes
git diff --cached --check

# Trailing whitespace in source and ordinary evidence files must still fail.
printf 'source line \n' > scripts/example.sh
printf 'evidence line \n' > "$session/notes.md"
git add scripts/example.sh "$session/notes.md"
if output=$(git diff --cached --check) ||
  [[ $output != *'scripts/example.sh:1: trailing whitespace.'* ||
     $output != *"$session/notes.md:1: trailing whitespace."* ]]; then
  echo "Expected Git to flag trailing whitespace outside solve.log" >&2
  exit 1
fi
echo "Session transcript whitespace check passed"
