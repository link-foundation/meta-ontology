import { expect, test } from '@playwright/test';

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
  await page.getByRole('searchbox').fill('Earth');
  await expect(
    page
      .getByRole('list', { name: 'Matching concepts' })
      .getByRole('button', { name: /Earth/ })
      .first(),
  ).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
