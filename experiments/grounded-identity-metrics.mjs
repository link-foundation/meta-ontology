// Comparable native process costs for a fixed number of R1 executions.
// The Linux process counters cover request parsing, execution and JSON output.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

import { semanticRequests } from '../examples/grounded/requests.mjs';
import { DEFAULT_BIN, runNative } from '../js/tests/parity.mjs';

const bin = process.argv[2] ?? DEFAULT_BIN;
const runs = Number(process.argv[3] ?? 100);
assert.ok(Number.isInteger(runs) && runs >= 1 && runs <= 200);
const [inspection, , sample] = semanticRequests();
const [input] = runNative(bin, [inspection]);
const measure = `
import resource
import subprocess
import sys
import time

start = time.monotonic()
proc = subprocess.run([sys.argv[1], 'kernel', 'api'], check=False)
usage = resource.getrusage(resource.RUSAGE_CHILDREN)
print(time.monotonic() - start, usage.ru_utime, usage.ru_maxrss, file=sys.stderr)
sys.exit(proc.returncode)
`;
const results = {};
for (const identity of ['occurrence', 'semantic']) {
  const request = { ...sample, identity };
  const inputLines = `${JSON.stringify(request)}\n`.repeat(runs);
  const child = spawnSync('python3', ['-c', measure, bin], {
    input: inputLines, encoding: 'utf8', maxBuffer: 8 << 20,
  });
  assert.ifError(child.error);
  assert.equal(child.status, 0, child.stderr);
  const responses = child.stdout.trim().split('\n').map((line) => JSON.parse(line));
  assert.equal(responses.length, runs);
  const [wallSeconds, userSeconds, peakRssKiB] = child.stderr.trim().split(' ').map(Number);
  const answer = responses[0];
  assert.ok(responses.every((response) => response.ok && response.verdict === 'PROVED'));
  results[identity] = { wallSeconds, userSeconds, peakRssKiB,
    links: answer.links, classes: answer.classes ?? null, facts: answer.facts,
    ruleSteps: answer.receipt.steps.length, relation: answer.relation_status };
}
console.log(JSON.stringify({ runs, sourceLinks: input.links, sourceClasses: input.grounded_classes, results }, null, 2));
