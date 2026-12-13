#!/usr/bin/env bash
set -euo pipefail

if ! previous=$(gh run list --workflow "$1" --branch "$BRANCH" --event "$EVENT" \
  --status success --limit 30 --json headSha --jq '.[].headSha'); then
  echo '::notice::Unable to query successful runs. Using the available comparison.'
  exit 0
fi

while IFS= read -r sha; do
  if [[ "$sha" != "$HEAD_SHA" && "$sha" =~ ^[0-9a-f]{40}$ ]] &&
    git merge-base --is-ancestor "$sha" "$HEAD_SHA" &&
    { [[ -z "${PR_BASE:-}" ]] || git merge-base --is-ancestor "$PR_BASE" "$sha"; }; then
    echo "Comparing against the previous successful revision $sha"
    echo "sha=$sha" >> "$GITHUB_OUTPUT"
    exit 0
  fi
done <<< "$previous"
