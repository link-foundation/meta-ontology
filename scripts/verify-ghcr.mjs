const registry = 'https://ghcr.io';
const [mode, imageTag, chartVersion] = process.argv.slice(2);
const access = mode === 'push' ? 'pull,push' : 'pull';
const repository = process.env.GITHUB_REPOSITORY?.toLowerCase();
if (!repository || !['push', 'public'].includes(mode)) throw new Error('Choose a registry check');
if (mode === 'public' && (!imageTag || !chartVersion)) {
  throw new Error('Provide the image tag and chart version to verify');
}

async function request(path, options = {}) {
  const url = new URL(path, registry);
  if (url.origin !== registry) throw new Error('Registry returned an unrelated upload URL');
  return fetch(url, { signal: AbortSignal.timeout(15_000), redirect: 'manual', ...options });
}

function requireStatus(response, expected, description) {
  if (response.status !== expected) {
    const status = response.status;
    const hint = status === 401 || status === 403
      ? mode === 'push'
        ? 'Authenticate the workflow to the GHCR package with packages: write.'
        : 'Make the GHCR package public in its GitHub package settings.'
      : 'Registry state could not be verified.';
    throw new Error(description + ' returned HTTP ' + status + '. ' + hint);
  }
}

async function check(image, tag, requiredPlatforms = []) {
  const credentials = mode === 'push'
    ? { Authorization: 'Basic ' + Buffer.from(process.env.GITHUB_ACTOR + ':' + process.env.GH_TOKEN).toString('base64') }
    : {};
  const scope = encodeURIComponent('repository:' + image + ':' + access);
  const grant = await request('/token?service=ghcr.io&scope=' + scope, { headers: credentials });
  requireStatus(grant, 200, image + ' token request');
  const { token } = await grant.json();
  if (!token) throw new Error(image + ' token response was empty');
  const headers = { Authorization: 'Bearer ' + token };
  const path = '/v2/' + image;

  if (mode === 'push') {
    const upload = await request(path + '/blobs/uploads/', { method: 'POST', headers });
    requireStatus(upload, 202, image + ' write preflight');
    const location = upload.headers.get('Location');
    if (!location) throw new Error(image + ' returned no upload location');
    const cleanup = await request(location, { method: 'DELETE', headers });
    if (cleanup.status === 405) {
      // GHCR can accept an upload but decline cancellation. The successful
      // POST already demonstrated write access and no blob was sent.
      console.warn(image + ' GHCR does not support cancelling this upload (HTTP 405).');
    } else {
      requireStatus(cleanup, 204, image + ' preflight cleanup');
    }
  } else {
    const manifest = await request(path + '/manifests/' + tag, {
      headers: { ...headers, Accept: 'application/vnd.oci.image.manifest.v1+json, application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.list.v2+json' },
    });
    requireStatus(manifest, 200, image + ':' + tag + ' anonymous pull');
    if (requiredPlatforms.length) {
      const index = await manifest.json();
      const platforms = Array.isArray(index?.manifests)
        ? index.manifests.map(({ platform }) => `${platform?.os}/${platform?.architecture}`)
        : [];
      const missing = requiredPlatforms.filter((platform) => !platforms.includes(platform));
      if (missing.length) {
        throw new Error(`${image}:${tag} is missing the following platforms: ${missing.join(', ')}`);
      }
    }
  }
  console.log(image + ' verified for ' + mode);
}

const owner = repository.split('/')[0];
const linuxPlatforms = ['linux/amd64', 'linux/arm64'];
const results = await Promise.allSettled([
  check(repository + '-rust', imageTag, linuxPlatforms),
  check(repository + '-js', imageTag, linuxPlatforms),
  check(owner + '/charts/meta-ontology', chartVersion),
]);
const failed = results.filter(({ status }) => status === 'rejected');
for (const { reason } of failed) console.error(reason.message);
if (failed.length) process.exitCode = 1;
