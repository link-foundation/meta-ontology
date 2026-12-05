#!/usr/bin/env bash
set -euo pipefail

tag=${1:-local}
if (( $# )); then shift; fi
container=
trap 'if [[ -n "$container" ]]; then docker logs "$container"; docker rm -f "$container" >/dev/null; fi' EXIT
for runtime in rust js; do
  printf 'Checking the %s service image\n' "$runtime"
  container=$(docker run -d --read-only --user 65532:65532 -p 127.0.0.1::3000 "meta-ontology-$runtime:$tag" "$@")
  address=$(docker port "$container" 3000/tcp)
  # A published port can reset connections while the service starts.
  curl --fail --silent --show-error --max-time 2 --retry 20 --retry-delay 1 --retry-all-errors \
    "http://$address/healthz" | jq -e '.status == "ok"'
  curl --fail --silent --show-error --max-time 5 "http://$address/concepts/thing" | jq -e '.name == "thing"'
  curl --fail --silent --show-error --max-time 15 "http://$address/kernel" \
    -H 'Content-Type: application/json' --data '{"command":"inspect","network":"anchor: anchor anchor\n"}' |
    jq -e '.ok and .facts[0].id == "anchor"'
  docker rm -f "$container" >/dev/null
  container=
done
