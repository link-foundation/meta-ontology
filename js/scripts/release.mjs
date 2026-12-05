import { execFileSync } from 'node:child_process';
import { appendFile, readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const packageRoot = fileURLToPath(new URL('../', import.meta.url));
const manifest = JSON.parse(await readFile(new URL('../package.json', import.meta.url), 'utf8'));
const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
const version = process.env.RELEASE_VERSION || cargo.match(/^version = "([^"]+)"$/m)?.[1];
if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error('Expected the released Cargo version');
const registry = 'https://registry.npmjs.org';
const packageUrl = `${registry}/${encodeURIComponent(manifest.name)}`;

function npm(...args) {
  execFileSync('npm', args, { cwd: packageRoot, stdio: 'inherit' });
}

async function checkTrustedPublisher() {
  const { ACTIONS_ID_TOKEN_REQUEST_URL: url, ACTIONS_ID_TOKEN_REQUEST_TOKEN: token } = process.env;
  if (!url || !token) throw new Error('Trusted publishing requires GitHub Actions id-token: write');
  const issuer = new URL(url);
  issuer.searchParams.set('audience', 'npm:registry.npmjs.org');
  const identity = await fetch(issuer, { headers: { Authorization: `Bearer ${token}` } });
  if (!identity.ok) throw new Error(`GitHub OIDC returned HTTP ${identity.status}`);
  const { value } = await identity.json();
  if (!value) throw new Error('GitHub OIDC did not provide an identity token');
  const exchange = await fetch(
    `${registry}/-/npm/v1/oidc/token/exchange/package/${encodeURIComponent(manifest.name)}`,
    { method: 'POST', headers: { Authorization: `Bearer ${value}` } },
  );
  if (!exchange.ok) {
    throw new Error(
      `npm token exchange returned HTTP ${exchange.status}. Verify npm trusts link-foundation/meta-ontology release.yml.`,
    );
  }
  if (!(await exchange.json()).token) throw new Error('npm OIDC did not return a publish token');
}

switch (process.argv[2]) {
  case 'preflight': {
    const [major, minor, patch] = execFileSync('npm', ['--version'], { encoding: 'utf8' })
      .trim()
      .split('.')
      .map(Number);
    if (major < 11 || (major === 11 && (minor < 5 || (minor === 5 && patch < 1))))
      throw new Error('Trusted publishing requires npm >=11.5.1');
    const published = await fetch(`${packageUrl}/${version}`);
    if (published.status === 200) {
      console.log(`${manifest.name}@${version} already exists`);
      await appendFile(process.env.GITHUB_OUTPUT, 'publish=false\n');
      break;
    }
    if (published.status !== 404)
      throw new Error(`npm registry version lookup returned HTTP ${published.status}`);
    const existing = await fetch(packageUrl, {
      headers: { accept: 'application/vnd.npm.install-v1+json' },
    });
    if (existing.status === 404 && !process.env.NODE_AUTH_TOKEN) {
      throw new Error(
        'First npm publication requires a package creation token in NPM_TOKEN. Run bootstrap-npm from main after adding the secret.',
      );
    }
    if (![200, 404].includes(existing.status))
      throw new Error(`npm registry package lookup returned HTTP ${existing.status}`);
    if (process.env.NODE_AUTH_TOKEN) npm('whoami', '--registry', registry);
    else await checkTrustedPublisher();
    await appendFile(process.env.GITHUB_OUTPUT, 'publish=true\n');
    break;
  }
  case 'publish': {
    const directory = process.argv[3] && path.resolve(process.argv[3]);
    if (directory) {
      const release = JSON.parse(await readFile(path.join(directory, 'release.json'), 'utf8'));
      if (release.version !== version) throw new Error('Archive version must match the release');
      npm(
        'publish',
        path.join(directory, release.filename),
        '--access',
        'public',
        '--provenance',
        '--registry',
        registry,
      );
    } else {
      npm('version', version, '--allow-same-version', '--no-git-tag-version', '--ignore-scripts');
      npm('publish', '--access', 'public', '--provenance', '--registry', registry);
    }
    break;
  }
  default:
    throw new Error('Choose preflight or publish');
}
