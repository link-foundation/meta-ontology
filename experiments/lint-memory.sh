#!/usr/bin/env bash
# What `kernel lint` costs on large files: the peak resident size and time.
#
#   experiments/lint-memory.sh <meta-ontology binary> <file.lino>...
#
# `kernel lint` once parsed a whole document into one tree, and the CLI
# held its text three times; on the 36 MB merge of the published ontologies
# (812,039 lines) that took 1,251 MB, so the 3.6 million lines of the merge
# with the Gene Ontology did not fit in 3 GB. It now reads one top-level
# statement at a time and holds one copy of the text. Each file is linted
# under a 3 GB address-space limit (LIMIT_KB to change it).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
kernel=$1
shift
printf 'file\tlines\tbytes\texit\tms\tpeak_mb\tsays\n'
for file in "$@"; do
  read -r rc ms kb < <(python3 -I "$here/popular-ontologies/measure.py" "${LIMIT_KB:-3000000}" \
    /dev/null /tmp/lint-memory.err "$kernel" kernel lint "$file")
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$file" "$(grep -c '' "$file")" "$(stat -c %s "$file")" \
    "$rc" "$ms" "$((kb / 1024))" "$(tail -1 /tmp/lint-memory.err)"
done
