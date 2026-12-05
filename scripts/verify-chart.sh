#!/usr/bin/env bash
set -euo pipefail

chart=deploy/helm/meta-ontology
for runtime in rust js; do
  helm lint "$chart" --strict --set "runtime=$runtime"
  manifest=$(helm template ontology "$chart" --set "runtime=$runtime" --set image.tag=sha-test)
  grep -q "image: \"ghcr.io/link-foundation/meta-ontology-$runtime:sha-test\"" <<< "$manifest"
  grep -q 'path: /healthz' <<< "$manifest"
  grep -q 'runAsNonRoot: true' <<< "$manifest"
done

if helm template ontology "$chart" --set runtime=invalid >/dev/null 2>&1; then
  echo 'The chart accepted an unsupported runtime' >&2
  exit 1
fi
