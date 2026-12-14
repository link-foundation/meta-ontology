import { appendFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const api = "https://crates.io/api/v1/crates";
const userAgent =
  "meta-ontology-release (https://github.com/link-foundation/meta-ontology)";

// The registry authenticates and scopes the request before reading the archive.
// Omit the archive length and bytes so the request cannot publish a version.
export async function checkPublisher(name, token, fetcher = fetch) {
  if (!token)
    throw new Error(
      "Configure crates.io trusted publishing or add CARGO_REGISTRY_TOKEN.",
    );
  const metadata = Buffer.from(
    JSON.stringify({ name, vers: "0.0.0-preflight" }),
  );
  const body = Buffer.alloc(4 + metadata.length);
  body.writeUInt32LE(metadata.length);
  metadata.copy(body, 4);
  let response;
  try {
    response = await fetcher(`${api}/new`, {
      method: "PUT",
      headers: {
        authorization: token,
        "content-type": "application/octet-stream",
        "user-agent": userAgent,
      },
      body,
      signal: AbortSignal.timeout(15000),
      redirect: "error",
    });
    if (response.status === 400) {
      const { errors } = await response.json();
      if (errors?.length === 1 && errors[0].detail === "invalid tarball length")
        return;
    }
  } catch {
    throw new Error(
      "Could not verify crates.io publishing access. The service returned no usable response.",
    );
  }
  if (response.status === 401 || response.status === 403) {
    throw new Error(
      `crates.io denied the publishing credential (HTTP ${response.status}). Verify its publish scope.`,
    );
  }
  throw new Error(
    `Could not verify crates.io publishing access (HTTP ${response.status}).`,
  );
}

async function main(mode, name, version) {
  if (mode === "check") {
    await checkPublisher(name, process.env.CARGO_REGISTRY_TOKEN);
    console.log(
      "crates.io accepted the publishing scope. The probe contained no archive.",
    );
    return;
  }
  if (mode !== "plan") throw new Error("Choose plan or check");
  let response;
  try {
    response = await fetch(
      `${api}/${encodeURIComponent(name)}/${encodeURIComponent(version)}`,
      {
        headers: { "user-agent": userAgent },
        signal: AbortSignal.timeout(15000),
        redirect: "error",
      },
    );
  } catch {
    throw new Error(
      "Could not verify the current crates.io version. Retry when the service recovers.",
    );
  }
  if (response.status !== 200 && response.status !== 404) {
    throw new Error(
      `Could not verify the current crates.io version (HTTP ${response.status}).`,
    );
  }
  if (response.status === 200) {
    const body = await response.json();
    if (body.version?.num !== version)
      throw new Error("Unexpected crates.io version metadata.");
  }
  await appendFile(
    process.env.GITHUB_OUTPUT,
    `required=${response.status === 404}\n`,
  );
}

if (
  process.argv[1] &&
  import.meta.url === pathToFileURL(process.argv[1]).href
) {
  try {
    await main(...process.argv.slice(2));
  } catch (error) {
    console.error(`::error::${error.message}`);
    process.exitCode = 1;
  }
}
