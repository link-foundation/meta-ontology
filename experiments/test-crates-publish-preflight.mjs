import assert from "node:assert/strict";
import test from "node:test";
import { checkPublisher } from "../scripts/preflight-crates-publish.mjs";

test("crates.io scope probe sends no archive bytes and requires the expected error", async () => {
  const body = { errors: [{ detail: "invalid tarball length" }] };
  await checkPublisher(
    "meta-ontology",
    "fixture-token",
    async (url, request) => {
      assert.equal(url, "https://crates.io/api/v1/crates/new");
      assert.equal(request.headers.authorization, "fixture-token");
      assert.equal(request.body.readUInt32LE(0), request.body.length - 4);
      assert.deepEqual(JSON.parse(request.body.subarray(4)), {
        name: "meta-ontology",
        vers: "0.0.0-preflight",
      });
      return Response.json(body, { status: 400 });
    },
  );
  await assert.rejects(
    checkPublisher("meta-ontology", "", () => assert.fail()),
    /trusted publishing/,
  );
  await assert.rejects(
    checkPublisher("meta-ontology", "fixture-token", async () =>
      Response.json({}, { status: 403 }),
    ),
    /denied the publishing credential/,
  );
  await assert.rejects(
    checkPublisher("meta-ontology", "fixture-token", async () =>
      Response.json({}, { status: 400 }),
    ),
    /Could not verify crates.io publishing access/,
  );
});
