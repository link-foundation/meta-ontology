#!/usr/bin/env bash
# Import the published ontologies fetch.sh downloaded, merge them into one
# network and prove statements that need more than one of them.
#
#   experiments/popular-ontologies/run.sh <work-dir> [stage...]
#
# Stages, in order (all of them when none is named):
#
#   prepare  unpack the FrameNet release into its own new directory
#   import   read every downloaded file into Links Notation, one at a time
#   formats  compare the five serialisations Schema.org publishes
#   merge    merge everything but the three largest dumps into one network,
#            in memory and again on disk (`--spill`), and compare the two
#   prove    prove statements across the merged ontologies
#   whole    merge again on disk with the large dumps added, one more each
#            time, up to every source in one network
#   report   write <work-dir>/REPORT.md from what the stages recorded
#
# Every command runs under an address-space limit (LIMIT_KB, 2.5 GB by
# default), so a stage that needs more memory fails and is reported as
# failing instead of exhausting the host. The `whole` stage has a limit of
# its own (WHOLE_LIMIT_KB, the same by default): give it what the host can
# spare. measure.py sets the limit and reads the peak memory the system
# accounted to the command (Python 3 on a Unix).
# The kernel binary is KERNEL, or the release build of this repository (built
# here when it is missing).
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
work=${1:?usage: run.sh <work-dir> [stage...]}
shift
stages=("$@")
[ ${#stages[@]} -gt 0 ] || stages=(prepare import formats merge prove whole report)

limit_kb=${LIMIT_KB:-2500000}
whole_limit_kb=${WHOLE_LIMIT_KB:-$limit_kb}
kernel=${KERNEL:-$repo/target/release/meta-ontology}
if [ ! -x "$kernel" ]; then
  (cd "$repo" && cargo build --release --bin meta-ontology)
fi
[ -d "$work/downloads" ] || {
  echo "no downloads in $work: run fetch.sh first" >&2
  exit 1
}
work=$(cd "$work" && pwd)
downloads=$work/downloads
results=$work/results
mkdir -p "$results"

# The three dumps of more than a million links each, smallest first: they
# are imported, kept out of the merge the proofs run over, and added to it
# one after another by the `whole` stage.
large=" go wordnet opencyc "
# Bounds of the proofs: the closure of the class hierarchies of the merged
# network is a few hundred thousand links.
max_facts=${MAX_FACTS:-5000000}
max_rounds=${MAX_ROUNDS:-200}

# measure <out> <err> cmd...: run a command under the memory limit and set
# m_rc, m_ms (wall clock) and m_kb (peak resident memory, as the system
# accounted it to the command when it ended).
measure() {
  local out=$1 err=$2 cost
  shift 2
  cost=$(python3 -I "$here/measure.py" "$limit_kb" "$out" "$err" "$@")
  read -r m_rc m_ms m_kb <<<"$cost"
}

sha() { sha256sum "$1" | cut -c1-16; }
size() { wc -c <"$1" | tr -d ' '; }
# What a run of `kernel import` said it read: "<format> <links> <statements>".
read_counts() {
  sed -n 's/^imported .* (\([a-z]*\)): \([0-9]*\) links from \([0-9]*\) statements$/\1 \2 \3/p' "$1" | head -1
}

# The files of a source, as fetch.sh saved them.
files_of() {
  grep -v '^#' "$here/sources.tsv" | awk -F'\t' -v s="$1" '$1 == s { print $2 }' |
    sed -e 's/\.gz$//' -e 's/\.head$//'
}
sources() { grep -v '^#' "$here/sources.tsv" | cut -f1 | awk 'NF && !seen[$0]++'; }

# Options an import needs beyond the file: KIF symbols have no namespace of
# their own, and the two SUMO files share one.
options_of() {
  case "$1" in
    sumo) echo "--namespace sumo" ;;
    *) echo "" ;;
  esac
}

stage_prepare() {
  local zip=$downloads/framenet/framenet.zip target=$work/prepared/framenet
  if [ ! -s "$zip" ]; then
    echo "prepare  FrameNet was not downloaded"
    return
  fi
  rm -rf "$target"
  mkdir -p "$target"
  # The frames, the relations between them and the semantic types are the
  # ontology; the annotated sentences and the indexes are corpus data.
  unzip -q -j "$zip" 'framenet_v17/frame/*.xml' 'framenet_v17/frRelation.xml' \
    'framenet_v17/semTypes.xml' -d "$target"
  echo "prepare  FrameNet: $(find "$target" -name '*.xml' | wc -l | tr -d ' ') documents"
}

# import_one <source> <file>: one line of imports.tsv.
import_one() {
  local source=$1 file=$2 path=$downloads/$1/$2 out err counts again same
  out=$work/lino/$source/$file.lino
  err=$work/logs/$source/$file.err
  mkdir -p "$(dirname "$out")" "$(dirname "$err")"
  if [ ! -s "$path" ]; then
    printf '%s\t%s\tunavailable\t-\t-\t-\t-\t-\t-\t-\t-\n' "$source" "$file" >>"$results/imports.tsv"
    echo "import   $source/$file: not downloaded"
    return
  fi
  # shellcheck disable=SC2046
  measure "$out" "$err" "$kernel" kernel import "$path" $(options_of "$source")
  if [ "$m_rc" -ne 0 ]; then
    printf '%s\t%s\tfailed (exit %s)\t%s\t-\t-\t%s\t%s\t-\t-\t-\n' "$source" "$file" "$m_rc" \
      "$(size "$path")" "$m_ms" "$m_kb" >>"$results/imports.tsv"
    echo "import   $source/$file: FAILED, see $err"
    return
  fi
  counts=$(read_counts "$err")
  # A second reading must give the same text, byte for byte. The large
  # dumps are read once: the first reading is the measurement.
  same=-
  if [ "$(size "$path")" -lt 60000000 ]; then
    again=$work/logs/$source/$file.again
    # shellcheck disable=SC2046
    "$kernel" kernel import "$path" $(options_of "$source") >"$again" 2>/dev/null
    if cmp -s "$out" "$again"; then same=yes; else same=NO; fi
    rm -f "$again"
  fi
  # shellcheck disable=SC2086
  set -- $counts
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$source" "$file" "$1" "$(size "$path")" \
    "$3" "$2" "$m_ms" "$m_kb" "$(size "$out")" "$(sha "$out")" "$same" >>"$results/imports.tsv"
  echo "import   $source/$file: $2 links from $3 statements, ${m_ms} ms, $((m_kb / 1024)) MB"
}

stage_import() {
  local source file dir stem links statements documents start ms failed
  printf 'source\tfile\tformat\tbytes\tstatements\tlinks\tms\tpeak_kb\tlino_bytes\tlino_sha256\trepeatable\n' \
    >"$results/imports.tsv"
  for source in $(sources); do
    [ "$source" != framenet ] || continue
    for file in $(files_of "$source"); do
      import_one "$source" "$file"
    done
  done
  # FrameNet is one document per frame: every one is read on its own and
  # the line of the table is their sum.
  dir=$work/prepared/framenet
  if [ -d "$dir" ]; then
    mkdir -p "$work/lino/framenet" "$work/logs/framenet"
    links=0 statements=0 documents=0 failed=0
    start=$(date +%s%N)
    for file in "$dir"/*.xml; do
      stem=$(basename "$file" .xml)
      if "$kernel" kernel import "$file" --namespace framenet \
        >"$work/lino/framenet/$stem.lino" 2>"$work/logs/framenet/$stem.err"; then
        # shellcheck disable=SC2046
        set -- $(read_counts "$work/logs/framenet/$stem.err")
        links=$((links + $2)) statements=$((statements + $3)) documents=$((documents + 1))
      else
        failed=$((failed + 1))
      fi
    done
    ms=$((($(date +%s%N) - start) / 1000000))
    printf 'framenet\t%s documents (%s failed)\tframenet\t%s\t%s\t%s\t%s\t-\t%s\t%s\t-\n' \
      "$documents" "$failed" "$(cat "$dir"/*.xml | wc -c | tr -d ' ')" "$statements" "$links" "$ms" \
      "$(cat "$work"/lino/framenet/*.lino | wc -c | tr -d ' ')" \
      "$(cat "$work"/lino/framenet/*.lino | sha256sum | cut -c1-16)" >>"$results/imports.tsv"
    echo "import   framenet: $documents documents, $links links from $statements statements, $ms ms"
  else
    printf 'framenet\tframenet.zip\tunavailable\t-\t-\t-\t-\t-\t-\t-\t-\n' >>"$results/imports.tsv"
  fi
}

# One ontology, five serialisations: the named hash of a network does not
# depend on how its links were written down, so equal hashes mean that the
# readers agree on every statement.
stage_formats() {
  local file path hash sorted reference=$work/formats/schema.ttl.sorted
  mkdir -p "$work/formats"
  printf 'file\tnamed_hash\tlinks_not_in_turtle\tof_which_rdfs_comment\n' >"$results/formats.tsv"
  for path in "$downloads/schema/schema.ttl" "$downloads"/schema-formats/schema.*; do
    [ -s "$path" ] || continue
    file=$(basename "$path")
    hash=$("$kernel" kernel hash --mode named --network "schema=$path" 2>/dev/null | head -1)
    sorted=$work/formats/$file.sorted
    # One line per link, so that two readings can be compared line by line:
    # what is indented under a line describes it, so every indented line is
    # written after the line it describes. A name on a line of its own
    # states nothing and is left out.
    "$kernel" kernel import "$path" --context schema 2>/dev/null |
      awk '{ text = $0; sub(/^ +/, "", text); depth = (length($0) - length(text)) / 2
             at[depth] = text
             if (depth > 0) print at[depth - 1] " | " text
             else if (text ~ / /) print text }' | sort -u >"$sorted"
    printf '%s\t%s\t%s\t%s\n' "$file" "$hash" \
      "$(comm -13 "$reference" "$sorted" | wc -l | tr -d ' ')" \
      "$(comm -13 "$reference" "$sorted" | grep -c 'rdfs\.comment' || true)" >>"$results/formats.tsv"
    echo "formats  $file: $hash"
  done
}

# The inputs of the merge: every source but the large ones, each under the
# name of its source. A directory is one input per file.
merge_inputs() {
  local source file
  for source in $(sources); do
    case "$large" in *" $source "*) continue ;; esac
    case "$source" in
      schema-formats) ;; # the same ontology as `schema`, four more times
      framenet) [ ! -d "$work/prepared/framenet" ] || echo "framenet=$work/prepared/framenet" ;;
      sumo) echo "sumo=$downloads/sumo" ;;
      wikidata)
        for file in $(files_of wikidata); do
          [ ! -s "$downloads/wikidata/$file" ] || echo "wikidata.${file%.*}=$downloads/wikidata/$file"
        done
        ;;
      *)
        for file in $(files_of "$source"); do
          [ ! -s "$downloads/$source/$file" ] || echo "$source=$downloads/$source/$file"
        done
        ;;
    esac
  done
  # What this repository says about how the ontologies relate.
  echo "alignments=$repo/networks/alignments"
}

record_merge() { # record_merge <name> <out> <err>
  local facts
  facts=$(sed -n 's/^merged \([0-9]*\) facts, \([0-9]*\) conflicts, \([0-9]*\) isolated\( (.*)\)\{0,1\}$/\1\t\2\t\3/p' "$3")
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$1" "$limit_kb" "$m_rc" \
    "$(grep -c '^imported ' "$3" || true)" "${facts:--\t-\t-}" "$m_ms" "$m_kb" "$(size "$2")" \
    "$([ "$m_rc" -ne 0 ] && echo - || sha "$2")" | sed 's/\\t/\t/g' >>"$results/merge.tsv"
}
merge_header=$(printf 'merge\tlimit_kb\texit\tdocuments\tfacts\tconflicts\tisolated\tms\tpeak_kb\tlino_bytes\tsha256')

stage_merge() {
  local out=$work/merged.lino err=$work/logs/merge.err inputs
  mkdir -p "$work/logs"
  mapfile -t inputs < <(merge_inputs)
  printf '%s\n' "$merge_header" >"$results/merge.tsv"
  measure "$out" "$err" "$kernel" kernel merge "${inputs[@]}"
  record_merge everything-but-the-large-dumps "$out" "$err"
  echo "merge    $(tail -1 "$err"), ${m_ms} ms, $((m_kb / 1024)) MB"
  [ "$m_rc" -eq 0 ] || return 0
  {
    printf 'lines\t%s\n' "$(grep -c '' "$out")"
    printf 'sha256\t%s\n' "$(sha "$out")"
    # The same merge again: the text must be the same, byte for byte.
    "$kernel" kernel merge "${inputs[@]}" 2>/dev/null | cmp -s - "$out" &&
      printf 'repeatable\tyes\n' || printf 'repeatable\tNO\n'
    # Where a link came from is a link of the merged network: `provenance
    # source` indented under a description, or the definition it is said of
    # written in doubled parentheses before it.
    printf 'provenance_links\t%s\n' \
      "$(awk '/^ +provenance [^ ()]+$/ || /^\(\(.*\)\) \(provenance [^ ()]+\)$/ { n++ }
              END { print n + 0 }' "$out")"
    # The same merge on disk: the same lines, grouped bucket by bucket.
    measure "$work/merged-on-disk.lino" "$work/logs/merge-on-disk.err" "$kernel" kernel merge \
      "${inputs[@]}" --spill "$work/spill"
    record_merge everything-but-the-large-dumps-on-disk "$work/merged-on-disk.lino" \
      "$work/logs/merge-on-disk.err"
    if [ "$m_rc" -eq 0 ] && cmp -s <(LC_ALL=C sort "$out") <(LC_ALL=C sort "$work/merged-on-disk.lino"); then
      printf 'same_lines_on_disk\tyes\n'
    else
      printf 'same_lines_on_disk\tNO (exit %s)\n' "$m_rc"
    fi
    printf 'peak_kb_on_disk\t%s\n' "$m_kb"
    rm -f "$work/merged-on-disk.lino"
  } >"$results/merged.tsv"
  cat "$results/merged.tsv"
}

# prove_one <expected verdict> <goal> <what it shows>
prove_one() {
  local out=$work/proofs/$n.txt verdict
  measure "$out" "$work/proofs/$n.err" "$kernel" kernel prove "$2" --network "$work/merged.lino" \
    --max-facts "$max_facts" --max-rounds "$max_rounds"
  verdict=$(head -1 "$out")
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$n" "$2" "$1" "${verdict:-none (exit $m_rc)}" "$m_ms" "$m_kb" "$3" \
    >>"$results/proofs.tsv"
  echo "prove    $2: ${verdict:-none (exit $m_rc)}, ${m_ms} ms, $((m_kb / 1024)) MB"
  n=$((n + 1))
}

stage_prove() {
  [ -s "$work/merged.lino" ] || {
    echo "prove    no merged network: run the merge stage first"
    return
  }
  mkdir -p "$work/proofs"
  printf 'n\tgoal\texpected\tverdict\tms\tpeak_kb\tshows\n' >"$results/proofs.tsv"
  n=1
  prove_one 'proven' 'wd.Q42 (rdf.type sumo.Entity)' \
    'Wikidata item, DBpedia class mapping and hierarchy, alignment of the top classes'
  prove_one 'proven' 'wd.Q42 (rdf.type schema.Person)' \
    'Wikidata item typed with a Schema.org class through the mapping DBpedia publishes'
  prove_one 'proven' 'sumo.Human (rdfs.subClassOf schema.Thing)' \
    'SUMO `subclass` read as `rdfs:subClassOf`, up to the top class of Schema.org'
  prove_one 'proven' 'framenet.frame/Abandonment (rdfs.subClassOf framenet.frame/Intentionally_affect)' \
    'FrameNet inheritance between frames read as `rdfs:subClassOf`'
  prove_one 'unknown' 'wd.Q42 (rdf.type sumo.Organization)' \
    'what does not follow is not proven: nothing makes a person an organization'
}

# Everything in one network: the merge again with the large dumps added,
# the smallest first and one more each time, under a limit of its own. It
# is held on disk (`--spill`, BUCKETS buckets): one input in memory at a
# time, then one bucket of the merged links. A merge that does not fit is
# recorded as failing and ends the stage; what was merged before it stands.
# The text of a merge is checked by `kernel lint` (one definition per
# name), whose time and peak memory are recorded, and removed.
stage_whole() {
  local limit_kb=$whole_limit_kb source file name='' added=() inputs lines
  local out=$work/whole.lino err=$work/logs/whole.err
  mkdir -p "$work/logs"
  mapfile -t inputs < <(merge_inputs)
  [ -s "$results/merge.tsv" ] || printf '%s\n' "$merge_header" >"$results/merge.tsv"
  printf 'merge\tlines\tone_definition_per_name\tlint_ms\tlint_peak_mb\n' >"$results/whole.tsv"
  for source in $large; do
    for file in $(files_of "$source"); do
      [ ! -s "$downloads/$source/$file" ] || added+=("$source=$downloads/$source/$file")
    done
    name=$name+$source
    measure "$out" "$err" "$kernel" kernel merge "${inputs[@]}" "${added[@]}" \
      --spill "$work/spill" --buckets "${BUCKETS:-256}"
    record_merge "everything$name-on-disk" "$out" "$err"
    echo "whole    $name: exit $m_rc after ${m_ms} ms at $((m_kb / 1024)) MB: $(grep -m1 '^merged \|failed' "$err")"
    if [ "$m_rc" -eq 0 ]; then
      lines=$(grep -c '' "$out")
      measure /dev/null "$work/logs/whole$name.lint" "$kernel" kernel lint "$out"
      printf 'everything%s\t%s\t%s\t%s\t%s\n' "$name" "$lines" \
        "$([ "$m_rc" -eq 0 ] && echo yes || echo NO)" "$m_ms" "$((m_kb / 1024))" >>"$results/whole.tsv"
      echo "lint     $name: $(tail -1 "$work/logs/whole$name.lint"), ${m_ms} ms at $((m_kb / 1024)) MB"
      m_rc=0
    fi
    rm -f "$out"
    [ "$m_rc" -eq 0 ] || break
  done
}

table() { # table <tsv>: a Markdown table of a TSV file with a header line
  awk -F'\t' 'NR == 1 { printf "|"; for (i = 1; i <= NF; i++) printf " %s |", $i; printf "\n|";
                        for (i = 1; i <= NF; i++) printf "---|"; printf "\n"; next }
              { printf "|"; for (i = 1; i <= NF; i++) { gsub(/\|/, "\\|", $i); printf " %s |", $i }; printf "\n" }' "$1"
}

stage_report() {
  local report=$work/REPORT.md
  {
    echo "# Importing and merging the published ontologies: measurements"
    echo
    echo "Written by \`experiments/popular-ontologies/run.sh\` on $(date -u +%Y-%m-%d) with"
    echo "\`$("$kernel" kernel version 2>/dev/null | head -1)\`, every command under an address-space limit of"
    echo "$((limit_kb / 1000)) MB (each merge says its own). Sizes are bytes, times are milliseconds of"
    echo "wall clock, memory is the peak resident size in kB as the system accounted it to the"
    echo "command when it ended. That figure has a floor of about 7,000 kB: the process that sets"
    echo "the limit and starts the command is counted in it, so the smallest runs all show about"
    echo "that much."
    echo
    echo "## Imports"
    echo
    echo "One line per downloaded file: what \`kernel import\` read and wrote. \`repeatable\` says"
    echo "whether a second reading gave the same text byte for byte (the files of more than"
    echo "60 MB are read once)."
    echo
    [ ! -s "$results/imports.tsv" ] || table "$results/imports.tsv"
    echo
    if [ -s "$results/imports.tsv" ]; then
      awk -F'\t' 'NR > 1 && $5 ~ /^[0-9]+$/ { s += $5; l += $6; f++ }
                  END { printf "In all: %d statements read into %d links from %d lines of the table.\n", s, l, f }' \
        "$results/imports.tsv"
    fi
    if [ -s "$work/unavailable.tsv" ]; then
      echo
      echo "Not downloaded in this run:"
      echo
      awk -F'\t' '{ printf "- `%s/%s` from <%s>\n", $1, $2, $3 }' "$work/unavailable.tsv"
    fi
    echo
    echo "## One ontology in five serialisations"
    echo
    echo "Schema.org publishes the same vocabulary as Turtle, N-Triples, N-Quads, RDF/XML and"
    echo "JSON-LD. Equal named hashes mean that the readers produced the same links."
    echo
    [ ! -s "$results/formats.tsv" ] || table "$results/formats.tsv"
    echo
    echo "## Merge"
    echo
    echo "\`kernel merge\` over the downloaded files themselves with the alignment network of"
    echo "this repository: first every source but the three dumps of more than a million links,"
    echo "in memory and then on disk (\`--spill\`); then on disk with those dumps added, one more"
    echo "each time (\`+go\`, \`+go+wordnet\`, \`+go+wordnet+opencyc\`). The second table is about"
    echo "the first merge, the one the proofs run over: \`same_lines_on_disk\` says whether the"
    echo "merge on disk wrote the same lines. The third is about the merges with the dumps: the"
    echo "lines of the merged text, whether \`kernel lint\` finds every name defined once, and"
    echo "the time and peak memory of that lint, which reads one statement at a time."
    echo
    [ ! -s "$results/merge.tsv" ] || table "$results/merge.tsv"
    echo
    [ ! -s "$results/merged.tsv" ] || table <(printf 'of the merged network\tvalue\n'; cat "$results/merged.tsv")
    echo
    [ ! -s "$results/whole.tsv" ] || table "$results/whole.tsv"
    echo
    echo "## Proofs across the merged ontologies"
    echo
    echo "\`kernel prove\` over the merged network (bounds: $max_facts derived links, $max_rounds rounds)."
    echo
    [ ! -s "$results/proofs.tsv" ] || table "$results/proofs.tsv"
    if [ -s "$work/proofs/1.txt" ]; then
      echo
      echo "The first proof, as the kernel prints it:"
      echo
      echo '```text'
      cat "$work/proofs/1.txt"
      echo '```'
    fi
  } >"$report"
  echo "report   $report"
}

for stage in "${stages[@]}"; do
  case "$stage" in
    prepare | import | formats | merge | prove | whole | report) "stage_$stage" ;;
    *)
      echo "unknown stage: $stage" >&2
      exit 1
      ;;
  esac
done
