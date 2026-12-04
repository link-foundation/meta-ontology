#!/usr/bin/env python3
"""Import the published Wikidata JSON array as bounded Links Notation shards."""

import argparse
import gzip
from pathlib import Path
import re
import shutil
import subprocess
import sys


MEASURE = Path(__file__).with_name('measure.py')
REPORT = re.compile(r'^imported .*: (\d+) links from (\d+) statements$', re.MULTILINE)


def entity_rows(source, limit):
    if source.readline(limit + 1).strip() != b'[':
        raise ValueError('the first line must open the Wikidata entity array')
    previous_separator = None
    while True:
        line = source.readline(limit + 1)
        if not line:
            raise ValueError('the entity array is missing its closing bracket')
        if len(line) > limit:
            raise ValueError('an entity exceeds the shard byte limit')
        entity = line.strip()
        if entity == b']':
            if previous_separator or any(
                block.strip() for block in iter(lambda: source.read(65536), b'')
            ):
                raise ValueError('unexpected data at the end of the entity array')
            return
        if not entity.startswith(b'{') or previous_separator is False:
            raise ValueError('expected one comma-separated entity object per line')
        previous_separator = entity.endswith(b',')
        yield entity.removesuffix(b',') + b'\n'


def import_shard(binary, output, source, index, entities):
    stem = output / f'shard-{index:06d}'
    lino = stem.with_suffix('.lino')
    log = stem.with_suffix('.log')
    result = subprocess.check_output(
        [sys.executable, MEASURE, '1600000', lino, log, binary,
         'kernel', 'import', '--format', 'wikidata', source], text=True,
    )
    status, milliseconds, peak_kib = result.split()
    report = REPORT.search(log.read_text(encoding='utf-8'))
    if status != '0' or report is None:
        raise ValueError(f'Wikidata import failed for shard {index}. See {log}.')
    with lino.open('rb') as facts, gzip.open(stem.with_suffix('.lino.gz'), 'wb') as compressed:
        shutil.copyfileobj(facts, compressed)
    lino.unlink()
    links, statements = report.groups()
    return f'{index}\t{entities}\t{statements}\t{links}\t{milliseconds}\t{peak_kib}\n'


def convert(binary, archive, output, limit):
    output.mkdir()
    source = output / 'input.ndjson'
    with gzip.open(archive, 'rb') as data, (output / 'shards.tsv').open('x') as table:
        table.write('shard\tentities\tstatements\tlinks\timporter_ms\tpeak_rss_kib\n')
        rows = entity_rows(data, limit)
        row = next(rows, b'')
        index = 0
        while row:
            size = entities = 0
            with source.open('wb') as shard:
                while row and size + len(row) <= limit:
                    shard.write(row)
                    size += len(row)
                    entities += 1
                    row = next(rows, b'')
            table.write(import_shard(binary, output, source, index, entities))
            table.flush()
            index += 1
        source.unlink(missing_ok=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('archive', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--shard-mib', type=int, choices=range(1, 65), default=32,
                        metavar='1–64')
    args = parser.parse_args()
    try:
        convert(args.binary.resolve(), args.archive, args.output, args.shard_mib * 1024**2)
    except (OSError, EOFError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(str(error))
