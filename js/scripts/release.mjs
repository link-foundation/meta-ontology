import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFile, readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

const packageRoot = fileURLToPath(new URL('../', import.meta.url));
const manifest = JSON.parse(await readFile(new URL('../package.json', import.meta.url), 'utf8'));
const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
const version = process.env.RELEASE_VERSION || cargo.match(/^version = "([^"]+)"$/m)?.[1];
if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error('Expected the released Cargo version');
const registry = 'https://registry.npmjs.org';
const packageUrl = `${registry}/${encodeURIComponent(manifest.name)}`;
const repo = 'link-foundation/meta-ontology';

function npm(...args) {
  execFileSync('npm', args, { cwd: packageRoot, stdio: 'inherit' });
}

async function request(label, url, options) {
  let response;
  try {
    response = await fetch(url, {
      ...options,
      signal: AbortSignal.timeout(15000),
      redirect: 'error',
    });
  } catch {
    throw new Error(`${label} is unreachable. Retry after the service recovers.`);
  }
  if (process.env.CI_VERBOSE === 'true') console.log(`${label}: HTTP ${response.status}`);
  return response;
}

async function checkTrustedPublisher() {
  const { ACTIONS_ID_TOKEN_REQUEST_URL: url, ACTIONS_ID_TOKEN_REQUEST_TOKEN: token } = process.env;
  if (!url || !token) throw new Error('Trusted publishing requires GitHub Actions id-token: write');
  const issuer = new URL(url);
  issuer.searchParams.set('audience', 'npm:registry.npmjs.org');
  const identity = await request('GitHub OIDC', issuer, {
    headers: { authorization: `Bearer ${token}` },
  });
  if (!identity.ok) throw new Error(`GitHub OIDC returned HTTP ${identity.status}`);
  const { value } = await identity.json();
  if (!value) throw new Error('GitHub OIDC did not provide an identity token');
  const exchange = await request(
    'npm OIDC exchange',
    `${registry}/-/npm/v1/oidc/token/exchange/package/${encodeURIComponent(manifest.name)}`,
    { method: 'POST', headers: { authorization: `Bearer ${value}` } },
  );
  if (!exchange.ok) {
    throw new Error(
      `npm token exchange returned HTTP ${exchange.status}. In npm package settings, authorize ${repo} release.yml for npm publish.`,
    );
  }
  if (!(await exchange.json()).token) throw new Error('npm OIDC did not return a publish token');
}

async function preflight(mode) {
  const installed = execFileSync('npm', ['--version'], { encoding: 'utf8' }).trim();
  const [major, minor, patch] = installed.split('.').map(Number);
  if (
    !/^\d+\.\d+\.\d+$/.test(installed) ||
    major < 11 ||
    (major === 11 && (minor < 5 || (minor === 5 && patch < 1)))
  ) {
    throw new Error('Trusted publishing requires npm >=11.5.1');
  }
  if (mode === '--if-crate-unpublished') {
    const source = await request(
      'crates.io version lookup',
      `https://crates.io/api/v1/crates/meta-ontology/${version}`,
      {
        headers: { 'user-agent': `meta-ontology-release (https://github.com/${repo})` },
      },
    );
    if (source.status === 200) {
      const metadata = await source.json();
      if (metadata.version?.num !== version)
        throw new Error('Unexpected crates.io version metadata');
      return false;
    }
    if (source.status !== 404)
      throw new Error(`crates.io version lookup returned HTTP ${source.status}`);
  }
  if (mode !== '--next') {
    const published = await request('npm version lookup', `${packageUrl}/${version}`);
    if (published.status === 200) {
      const metadata = await published.json();
      if (metadata.name !== manifest.name || metadata.version !== version) {
        throw new Error('Unexpected npm version metadata');
      }
      console.log(`${manifest.name}@${version} already exists`);
      return false;
    }
    if (published.status !== 404)
      throw new Error(`npm registry version lookup returned HTTP ${published.status}`);
  }
  const existing = await request('npm package lookup', packageUrl, {
    headers: { accept: 'application/vnd.npm.install-v1+json' },
  });
  if (![200, 404].includes(existing.status))
    throw new Error(`npm registry package lookup returned HTTP ${existing.status}`);
  if (existing.status === 200 && (await existing.json()).name !== manifest.name) {
    throw new Error('Unexpected npm package metadata');
  }
  if (process.env.NODE_AUTH_TOKEN) {
    npm('whoami', '--registry', registry, '--fetch-timeout=15000', '--fetch-retries=1');
  } else if (existing.status === 404) {
    throw new Error(
      'First npm publication requires a package creation token in NPM_TOKEN. Add the secret and run bootstrap-npm from main.',
    );
  } else {
    await checkTrustedPublisher();
  }
  return true;
}

async function checkedArchive(directory) {
  if (!directory) throw new Error('Provide the checked release archive directory');
  const release = JSON.parse(await readFile(path.join(directory, 'release.json'), 'utf8'));
  const digest = release.sha256;
  if (
    release.version !== version ||
    release.package !== manifest.name ||
    !/^[a-f0-9]{64}$/.test(digest) ||
    release.filename !== `${manifest.name}-${version}-sha256-${digest}.tgz`
  ) {
    throw new Error('Archive manifest must match the package name, release version and digest');
  }
  const filename = path.resolve(directory, release.filename);
  const bytes = await readFile(filename);
  if (createHash('sha256').update(bytes).digest('hex') !== digest) {
    throw new Error('Release archive checksum mismatch');
  }
  return { filename, integrity: `sha512-${createHash('sha512').update(bytes).digest('base64')}` };
}

async function verifyPublication(integrity) {
  let status;
  for (let attempt = 0; attempt < 5; attempt++) {
    if (attempt > 0) await delay(2000 * attempt);
    const response = await request('Public npm version lookup', `${packageUrl}/${version}`);
    status = response.status;
    if (response.ok) {
      const { dist } = await response.json();
      if (dist?.integrity !== integrity) throw new Error('Public npm archive integrity mismatch');
      console.log(
        `Public npm metadata confirms the checked archive for ${manifest.name}@${version}`,
      );
      return;
    }
    if (![404, 429].includes(status) && status < 500) break;
  }
  throw new Error(`Could not verify the public npm version: HTTP ${status}`);
}

try {
  switch (process.argv[2]) {
    case 'preflight': {
      const mode = process.argv[3];
      if (mode && !['--next', '--if-crate-unpublished'].includes(mode))
        throw new Error('Unknown npm preflight mode');
      const publish = await preflight(mode);
      await appendFile(process.env.GITHUB_OUTPUT, `publish=${publish}\n`);
      break;
    }
    case 'publish': {
      const { filename } = await checkedArchive(process.argv[3]);
      npm(
        'publish',
        filename,
        '--ignore-scripts',
        '--access',
        'public',
        '--provenance',
        '--registry',
        registry,
      );
      break;
    }
    case 'verify': {
      const { integrity } = await checkedArchive(process.argv[3]);
      await verifyPublication(integrity);
      break;
    }
    default:
      throw new Error('Choose preflight, publish or verify');
  }
} catch (error) {
  console.error(`::error::${error.message}`);
  process.exitCode = 1;
}
