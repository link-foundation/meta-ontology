# ConceptNet 5.7 import

The upstream release distributes its assertions as one tab-separated gzip
archive. The downloaded archive is 497,963,447 bytes and its SHA-256 is
`accd65fe94038584295574ddc26e1500c1919c8c4532bf771811cafd0948af7e`.
It expands to 10,157,160,611 bytes. The conventional import command reads
one input file into memory, which exceeds the 3,135,365,120-byte container
limit for the uncompressed release. [ConceptNet Downloads](https://github.com/commonsense/conceptnet5/wiki/Downloads)

The [verification experiment](../../../experiments/popular-ontologies/import-conceptnet-release.sh)
decompresses the source into at most 200,000 rows per shard. It uses the
native ConceptNet importer with a 1,600,000 KiB address-space cap for each
shard, checks the importer's statement count against the source row count,
and stores each Links Notation document as a separate gzip file. The raw
shard is removed once those checks pass. The shell checks the gzip reader's
exit status, so a truncated source cannot pass as a complete run.

## Results

The run verified all 34,074,917 assertions in 171 shards. Their compressed
Links Notation output totals 286,634,536 bytes and passes `gzip -t`. The
import subprocesses took 1,285,989 ms in total and peaked at 278,540 KiB RSS.
Those measurements exclude decompression, validation, and compression by
the wrapper. The [per-shard measurements](data/conceptnet-import.tsv)
record the assertion counts, timings, and memory use.

The importer counted 34,074,917 rows with assertion annotations it omitted.
The conventional disk-spill merge was verified separately over the first
100,000 assertions. It wrote 200,002 facts including provenance, with zero
conflicts and zero isolated facts. The complete converted shards can feed a
wider merge. The full cross-ontology merge, proof closure, and import of
assertion weights, sources, and surface text remain open.

## Reproduce

The experiment uses Bash, GNU `split`, Python 3, and `gzip`. Allow space for
the compressed input and converted shards. The output directory must be new.

```sh
cargo build --locked --release --bin meta-ontology
curl -fL 'https://s3.amazonaws.com/conceptnet/downloads/2019/edges/conceptnet-assertions-5.7.0.csv.gz' \
  -o conceptnet-assertions-5.7.0.csv.gz
printf '%s\n' 'accd65fe94038584295574ddc26e1500c1919c8c4532bf771811cafd0948af7e  conceptnet-assertions-5.7.0.csv.gz' | sha256sum -c -
bash experiments/popular-ontologies/import-conceptnet-release.sh \
  target/release/meta-ontology conceptnet-assertions-5.7.0.csv.gz conceptnet-import
```
