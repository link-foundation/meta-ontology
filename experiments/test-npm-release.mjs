import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const script = fileURLToPath(
  new URL("../js/scripts/release.mjs", import.meta.url),
);
test("npm release checks distinguish bootstrap, existing versions, and registry errors", async () => {
  const work = await mkdtemp(path.join(tmpdir(), "meta-ontology-npm-test-"));
  try {
    const output = path.join(work, "output");
    const npm = path.join(work, "npm");
    const preload = path.join(work, "fetch.mjs");
    await writeFile(
      npm,
      '#!/bin/sh\nif [ "$1" = --version ]; then echo 11.19.1; else echo "npm $*"; fi\n',
      {
        mode: 0o755,
      },
    );
    await writeFile(
      preload,
      `
const responses = JSON.parse(process.env.MOCK_RESPONSES);
globalThis.fetch = async (url) => {
  const [expected, status, body] = responses.shift();
  if (!String(url).startsWith(expected)) throw new Error('unexpected network call');
  return new Response(JSON.stringify(body ?? {}), { status });
};`,
    );
    const url = "https://registry.npmjs.org/meta-ontology-kernel";
    function run(args, responses, env = {}) {
      return spawnSync(
        process.execPath,
        ["--import", preload, script, ...args],
        {
          encoding: "utf8",
          timeout: 5000,
          env: {
            ...process.env,
            ACTIONS_ID_TOKEN_REQUEST_URL: "",
            ACTIONS_ID_TOKEN_REQUEST_TOKEN: "",
            NODE_AUTH_TOKEN: "",
            RELEASE_VERSION: "0.19.0",
            GITHUB_OUTPUT: output,
            MOCK_RESPONSES: JSON.stringify(responses),
            PATH: `${work}:${process.env.PATH}`,
            ...env,
          },
        },
      );
    }
    const versionMissing = [url + "/0.19.0", 404];
    const packageMissing = [url, 404];
    let result = run(["preflight"], [versionMissing, packageMissing]);
    assert.equal(result.status, 1);
    assert.match(
      result.stderr,
      /First npm publication requires a package creation token/,
    );

    result = run(["preflight"], [versionMissing, [url, 503]], {
      NODE_AUTH_TOKEN: "test-token",
    });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /package lookup returned HTTP 503/);

    result = run(
      ["preflight", "--if-crate-unpublished"],
      [["https://crates.io/", 200, { version: { num: "0.19.0" } }]],
    );
    assert.equal(result.status, 0, result.stderr);
    result = run(["preflight"], [[url + "/0.19.0", 200]]);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /Unexpected npm version metadata/);
    result = run(
      ["preflight"],
      [
        [
          url + "/0.19.0",
          200,
          { name: "meta-ontology-kernel", version: "0.19.0" },
        ],
      ],
    );
    assert.equal(result.status, 0, result.stderr);
    result = run(["preflight", "--next"], [packageMissing], {
      NODE_AUTH_TOKEN: "test-token",
    });
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /npm whoami/);

    result = run(
      ["preflight"],
      [
        versionMissing,
        [url, 200, { name: "meta-ontology-kernel" }],
        ["https://identity.invalid/", 200, { value: "test-identity" }],
        [
          "https://registry.npmjs.org/-/npm/v1/oidc/",
          200,
          { token: "test-publish-token" },
        ],
      ],
      {
        ACTIONS_ID_TOKEN_REQUEST_URL: "https://identity.invalid/",
        ACTIONS_ID_TOKEN_REQUEST_TOKEN: "test-request-token",
      },
    );
    assert.equal(result.status, 0, result.stderr);
    assert.equal(
      await readFile(output, "utf8"),
      "publish=false\npublish=false\npublish=true\npublish=true\n",
    );

    const archive = path.join(work, "archive");
    await mkdir(archive);
    const bytes = "archive fixture";
    const sha256 = createHash("sha256").update(bytes).digest("hex");
    const filename = `meta-ontology-kernel-0.19.0-sha256-${sha256}.tgz`;
    await writeFile(
      path.join(archive, "release.json"),
      JSON.stringify({
        filename,
        sha256,
        package: "meta-ontology-kernel",
        version: "0.19.0",
      }),
    );
    await writeFile(path.join(archive, filename), "wrong bytes");
    result = run(["publish", archive], []);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /checksum mismatch/);
    await writeFile(path.join(archive, filename), bytes);
    result = run(["publish", archive], []);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /npm publish .* --ignore-scripts/);
    const integrity = `sha512-${createHash("sha512").update(bytes).digest("base64")}`;
    const versionUrl = url + "/0.19.0";
    result = run(
      ["verify", archive],
      [[versionUrl, 200, { dist: { integrity } }]],
    );
    assert.equal(result.status, 0, result.stderr);
    result = run(
      ["verify", archive],
      [[versionUrl, 200, { dist: { integrity: "wrong" } }]],
    );
    assert.equal(result.status, 1);
    assert.match(result.stderr, /archive integrity mismatch/);
  } finally {
    await rm(work, { recursive: true, force: true });
  }
});
