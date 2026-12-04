#!/usr/bin/env bash
set -euo pipefail

container=
trap 'if [[ -n "$container" ]]; then docker logs "$container"; docker rm -f "$container" >/dev/null; fi' EXIT
for runtime in rust js; do
  container=$(docker run -d --read-only --user 65532:65532 -p 127.0.0.1::3000 "meta-ontology-$runtime:local")
  address=$(docker port "$container" 3000/tcp)
  curl --fail --silent --show-error --retry 20 --retry-connrefused "http://$address/healthz" | jq -e '.status == "ok"'
  curl --fail --silent --show-error "http://$address/concepts/thing" | jq -e '.name == "thing"'
  curl --fail --silent --show-error "http://$address/kernel" \
    -H 'Content-Type: application/json' --data '{"command":"inspect","network":"anchor: anchor anchor\n"}' |
    jq -e '.ok and .facts[0].id == "anchor"'
  docker rm -f "$container" >/dev/null
  container=
done
