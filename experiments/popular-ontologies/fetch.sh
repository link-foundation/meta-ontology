#!/usr/bin/env bash
# Download the published ontologies listed in sources.tsv.
#
#   experiments/popular-ontologies/fetch.sh <work-dir>
#
# Every source gets its own directory under <work-dir>/downloads, created
# here and holding nothing but what was downloaded. A file that is already
# there is kept, so a run can be repeated. What cannot be downloaded is
# written to <work-dir>/unavailable.tsv and the run goes on: the import
# reports it as unavailable instead of pretending.
#
# The requests carry a generic client name and nothing else.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=${1:?usage: fetch.sh <work-dir>}
agent="ontology-import-check/1.0"
# ConceptNet publishes one 475 MB table; the experiment reads its first
# megabytes, which hold whole lines of real assertions.
head_bytes=${HEAD_BYTES:-3000000}

mkdir -p "$work/downloads"
: >"$work/unavailable.tsv"

grep -v '^#' "$here/sources.tsv" | while IFS=$'\t' read -r source file accept url; do
  [ -n "$source" ] || continue
  dir="$work/downloads/$source"
  mkdir -p "$dir"
  kept=${file%.gz}
  kept=${kept%.head}
  if [ -s "$dir/$kept" ]; then
    echo "have     $source/$kept"
    continue
  fi
  args=(-fsSL -A "$agent" --retry 2 --max-time 1800 -o "$dir/$file")
  [ "$accept" = "-" ] || args+=(-H "Accept: $accept")
  case "$file" in *.head.gz) args+=(-r "0-$head_bytes") ;; esac
  if ! curl "${args[@]}" "$url"; then
    rm -f "$dir/$file"
    printf '%s\t%s\t%s\n' "$source" "$kept" "$url" >>"$work/unavailable.tsv"
    echo "MISSING  $source/$kept"
    continue
  fi
  case "$file" in
    *.head.gz)
      # A cut gzip stream ends in an error; the whole lines before it are kept.
      { gzip -dc "$dir/$file" 2>/dev/null || true; } | sed '$d' >"$dir/$kept"
      rm -f "$dir/$file"
      ;;
    *.gz)
      gzip -d "$dir/$file"
      ;;
  esac
  echo "fetched  $source/$kept ($(wc -c <"$dir/$kept") bytes)"
done
