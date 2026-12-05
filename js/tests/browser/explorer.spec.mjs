import { expect, test } from '@playwright/test';

test('draw self-cycles outside the concept in focused and overview graphs', async ({ page }) => {
  await page.goto('./');
  const node = page.locator('.react-flow__node[aria-label="Thing"]');
  const loop = page.locator(
    '.react-flow__edge[aria-label="Thing to Thing, cycle"] .react-flow__edge-path',
  );
  await expect(node).toBeVisible();
  const height = await node.evaluate((element) => element.offsetHeight);
  await expect.poll(() => loop.evaluate((path) => path.getBBox().height)).toBeGreaterThan(height);
  await page.getByRole('button', { name: 'Browse all', exact: true }).click();
  await expect.poll(() => loop.evaluate((path) => path.getBBox().height)).toBeGreaterThan(height);
});

test('browse the entire catalog and return to the selected concept', async ({ page }) => {
  await page.goto('./');
  await expect(page.getByRole('heading', { name: 'Thing', level: 1, exact: true })).toBeVisible();
  await page.getByLabel('Relationship direction').selectOption('out');
  const graphNodes = page.locator('.react-flow__node');
  const focusedCount = await graphNodes.count();
  await expect(page.getByRole('button', { name: 'Browse all', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Browse all', exact: true }).click();
  await expect(page.getByLabel('Relationship direction')).toBeDisabled();
  await expect(page.getByLabel('Relationship direction')).toHaveValue('both');
  const conceptCount = await page.locator('.list-heading span').last().textContent();
  await expect(graphNodes).toHaveCount(Number(conceptCount));
  expect(await graphNodes.count()).toBeGreaterThan(focusedCount);
  await expect(page.locator('.react-flow__edge[aria-label$=", cycle"]').first()).toBeAttached();
  await page.locator('.react-flow__node[aria-label="someone"]').click();
  await expect(graphNodes).toHaveCount(Number(conceptCount));
  await page.getByRole('button', { name: 'Focus concept', exact: true }).click();
  await expect(page.getByLabel('Relationship direction')).toHaveValue('out');
  await expect(page.getByRole('heading', { name: 'someone', level: 1, exact: true })).toBeVisible();
  await expect.poll(() => graphNodes.count()).toBeLessThan(Number(conceptCount));
});

test('retain deployed concept links when navigating and reloading', async ({ page }) => {
  await page.goto('./?concept=definition');
  await expect(
    page.getByRole('heading', { name: 'Definition', level: 1, exact: true }),
  ).toBeVisible();
  await page.getByRole('link', { name: 'Meta Ontology home' }).click();
  await expect(page.getByRole('heading', { name: 'Thing', level: 1, exact: true })).toBeVisible();
  await page.goto('./?concept=definition');
  await page.getByRole('searchbox').fill('someone');
  await page
    .getByRole('list', { name: 'Matching concepts' })
    .getByRole('button', { name: 'someone', exact: true })
    .click();
  expect(new URL(page.url()).searchParams.has('concept')).toBe(false);
  await page.reload();
  await expect(page.getByRole('heading', { name: 'someone', level: 1, exact: true })).toBeVisible();
});

test('show translated Links Notation for the catalog', async ({ page }) => {
  await page.goto('./');
  await expect(page.getByRole('button', { name: 'Links Notation', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Links Notation', exact: true }).click();
  await expect(page.locator('.source-view pre')).toContainText('thing');
  await page.getByLabel('Ontology language').selectOption('ru');
  await expect(page.locator('.source-view pre')).toContainText(/\p{Script=Cyrillic}/u);
  await page.getByLabel('Ontology language').selectOption('en');
  await expect(page.locator('.source-view pre')).not.toContainText(/\p{Script=Cyrillic}/u);
});

test('browse catalog, follow cycle relationships and open the kernel workbench', async ({
  page,
}) => {
  const errors = [];
  const wasmRequests = [];
  page.on('pageerror', (error) => errors.push(error.message));
  page.on('request', (request) => {
    if (new URL(request.url()).pathname.endsWith('.wasm')) wasmRequests.push(request.url());
  });
  await page.goto('./');
  await expect(page.getByRole('heading', { name: 'Thing', level: 1, exact: true })).toBeVisible();
  await expect(page.getByText('in cycles', { exact: false })).toBeVisible();
  await page.getByRole('button', { name: /^Relations/ }).click();
  await expect(page.getByRole('button', { name: /cycle/ }).first()).toBeVisible();
  await page.keyboard.press('/');
  await expect(page.getByRole('searchbox')).toBeFocused();
  await page.getByRole('searchbox').fill('someone');
  await page
    .getByRole('list', { name: 'Matching concepts' })
    .getByRole('button', { name: 'someone', exact: true })
    .click();
  await expect(page.getByRole('heading', { name: 'someone', level: 1, exact: true })).toBeVisible();
  await page.reload();
  await expect(page.getByRole('heading', { name: 'someone', level: 1, exact: true })).toBeVisible();
  await page.getByLabel('Ontology language').selectOption('es');
  await expect(page.getByRole('heading', { name: 'alguien', level: 1, exact: true })).toBeVisible();
  expect(wasmRequests).toHaveLength(0);
  await page.getByRole('button', { name: 'Kernel workbench' }).click();
  await page.getByRole('button', { name: 'Run request' }).click();
  await expect(page.getByText('"verdict": "proven"', { exact: false })).toBeVisible();
  expect(wasmRequests).toHaveLength(1);
  expect(errors).toEqual([]);
});

test('open a local ontology without an HTTP service', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('./');
  await page.getByLabel('Open ontology file').setInputFiles({
    name: 'sample.ttl',
    mimeType: 'text/turtle',
    buffer: Buffer.from('@prefix ex: <http://example.org/> .\nex:Moon ex:orbits ex:Earth .'),
  });
  await expect(page.getByText('Opened sample.ttl')).toBeVisible();
  await expect(page.getByLabel('Ontology', { exact: true })).toHaveValue('local:sample.ttl');
  await expect(page.getByRole('button', { name: 'Copy link' })).toHaveCount(0);
  await page.getByRole('link', { name: 'Meta Ontology home' }).click();
  await page.getByLabel('Ontology', { exact: true }).selectOption('local:sample.ttl');
  await page.getByRole('searchbox').fill('Earth');
  await expect(
    page
      .getByRole('list', { name: 'Matching concepts' })
      .getByRole('button', { name: /Earth/ })
      .first(),
  ).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
