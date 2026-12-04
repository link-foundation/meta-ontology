#!/usr/bin/env bash
# Convert the complete ConceptNet assertion archive with the native importer.
# Usage: import-conceptnet-release.sh <meta-ontology binary> <archive.gz> <output dir>
# Each output shard is an independent Links Notation document.
set -euo pipefail

kernel=$(realpath "${1:?missing meta-ontology binary}")
archive=$(realpath "${2:?missing ConceptNet archive}")
out=${3:?missing output directory}
measure=$(realpath "$(dirname "$0")/measure.py")
mkdir -- "$out"
out=$(realpath "$out")
sha256sum "$archive" > "$out/input.sha256"
export kernel measure

gzip -dc -- "$archive" | split --lines=200000 --numeric-suffixes=0 \
  --suffix-length=4 --additional-suffix=.tsv --filter='
    set -eu
    cat > "$FILE"
    result=$(python3 "$measure" 1600000 "$FILE.lino" "$FILE.log" \
      "$kernel" kernel import --format conceptnet "$FILE")
    read -r status elapsed peak <<EOF
$result
EOF
    if [ "$status" != 0 ]; then
      printf "Shard %s failed with status %s\n" "$FILE" "$status" >&2
      cat "$FILE.log" >&2
      exit 1
    fi
    gzip -1n "$FILE.lino"
    reported=$(awk "/^imported .* from .* statements$/ { print \$(NF-1) }" "$FILE.log")
    rows=$(awk "END { print NR }" "$FILE")
    test "$reported" = "$rows"
    printf "%s\t%s\t%s\t%s\n" "${FILE##*/}" "$rows" "$elapsed" "$peak"
    rm "$FILE"
  ' - "$out/shard-" > "$out/shards.tsv"

awk -F '\t' '
  { rows += $2; milliseconds += $3; if ($4 > peak) peak = $4 }
  END {
    printf "Shards: %d\nAssertions: %.0f\nImporter time (ms): %.0f\nPeak importer RSS (KiB): %d\n",
      NR, rows, milliseconds, peak
  }
' "$out/shards.tsv" | tee "$out/summary.txt"
