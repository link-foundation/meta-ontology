# Wikidata dump import experiment

The December 2, 2026 Wikidata JSON entity dump was 157,553,147,876 bytes
compressed. The publisher serves a JSON array with one entity per line. The
existing native reader accepts both JSON arrays and newline-delimited
entities, and the conventional CLI loads each input file into memory.
[Wikidata dump documentation](https://www.wikidata.org/wiki/Wikidata:Database_download) ·
[Wikidata entity dumps](https://dumps.wikimedia.org/wikidatawiki/entities/)

The [verification experiment](../../../experiments/popular-ontologies/import-wikidata-dump.py)
checks the array framing and writes bounded newline-delimited shards. It
passes each to the native importer, records the importer's statement count
and omissions, and compresses the Links Notation output. Each import runs
with a 1,600,000 KiB address-space cap. A row larger than the chosen shard
limit, an invalid array, or a truncated gzip stream fails the run.

## Verified sample

The sample came from bytes 0–8,388,607 of the official gzip archive. The
server responded with `206 Partial Content` and the prefix SHA-256 was
`9467a1ca1167e0cdc915b8a59a31495bf794105b1b7fd8723fa2873bf86aa9e1`.
The first 100 complete, distinct entities were wrapped in a valid JSON
array and compressed for the experiment.

The experiment processed 53,981 statements in six shards at 4 MiB each.
The same native reader reported 53,981 statements when it imported the
sample as one array. The [shard report](data/wikidata-sample.tsv) records
the individual counts and a peak importer RSS of 49,792 KiB. Individual
shard link counts include repeated prefix declarations and may differ from
the combined document after deduplication. A 1 MiB shard cap was too small
for the longest sampled entity, which occupied 2,310,416 bytes. The framing
checks rejected fixtures with a trailing comma or missing closing bracket.

## Run on a complete archive

```sh
cargo build --locked --release --bin meta-ontology
python3 experiments/popular-ontologies/import-wikidata-dump.py \
  target/release/meta-ontology wikidata-all.json.gz wikidata-shards
```

The dump, converted shards, and a cross-ontology merge need allocated
storage. The complete December release, its annotation coverage, and the
merged network have yet to be verified.
