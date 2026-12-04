// The Pages deploy action lists run artifacts immediately after upload. The
// REST listing can lag behind a successful upload, so wait for that exact ID.
import { setTimeout as sleep } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';

export async function waitForPagesArtifact({
  url,
  token,
  artifactId,
  artifactName = 'github-pages',
  attempts = 15,
  request = fetch,
  wait = sleep,
}) {
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    const response = await request(url, {
      headers: {
        Authorization: `Bearer ${token}`,
        Accept: 'application/vnd.github+json',
      },
    });
    if (!response.ok) throw new Error(`Pages artifact lookup returned HTTP ${response.status}`);
    const { artifacts } = await response.json();
    if (
      artifacts.some(
        ({ id, name, expired }) =>
          String(id) === String(artifactId) && name === artifactName && !expired,
      )
    )
      return;
    if (attempt + 1 < attempts) await wait(2000);
  }
  throw new Error(
    'The uploaded Pages artifact is still absent from the REST listing; retry the deployment after GitHub artifact metadata becomes available.',
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const {
    GITHUB_API_URL,
    GITHUB_REPOSITORY,
    GITHUB_RUN_ID,
    GH_TOKEN,
    PAGES_ARTIFACT_ID,
    PAGES_ARTIFACT_NAME,
  } = process.env;
  if (!GH_TOKEN || !PAGES_ARTIFACT_ID) throw new Error('Expected GH_TOKEN and PAGES_ARTIFACT_ID');
  await waitForPagesArtifact({
    url: `${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/actions/runs/${GITHUB_RUN_ID}/artifacts?per_page=100`,
    token: GH_TOKEN,
    artifactId: PAGES_ARTIFACT_ID,
    artifactName: PAGES_ARTIFACT_NAME,
  });
}
