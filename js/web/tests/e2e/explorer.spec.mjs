import { expect, test } from '@playwright/test';

test('browse cycles, visit concept permalinks, render and prove in WebAssembly', async ({
  page,
}) => {
  await page.goto('./?concept=thing');
  await expect(page.getByRole('heading', { name: 'Thing', exact: true })).toBeVisible();
  await expect(page.getByText('Part of a cycle')).toBeVisible();
  await expect(page.getByRole('img', { name: /Directed concept graph/ })).toBeVisible();
  const count = page.getByText(/\d+ concepts · \d+ links/);
  const previous = await count.textContent();
  await page.getByRole('button', { name: 'Browse all', exact: true }).click();
  await expect(count).not.toHaveText(previous);
  await page.getByRole('button', { name: 'Focus concept', exact: true }).click();
  await expect(count).toHaveText(previous);
  await page.getByRole('button', { name: 'Prove', exact: true }).click();
  await expect(page.getByRole('status')).toContainText('proven');
  await page.getByRole('combobox', { name: 'Language' }).selectOption('ru');
  await page.getByRole('button', { name: 'Links Notation' }).click();
  await expect(page.locator('.notation pre')).toContainText(/\p{Script=Cyrillic}/u);
  await page.getByRole('searchbox').fill('definition');
  await page.getByRole('button', { name: /^Definition\s/i }).click();
  await expect(page).toHaveURL(/concept=definition/);
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Definition', exact: true })).toBeVisible();
  await page.getByText('Kernel API', { exact: true }).click();
  await page.getByRole('button', { name: 'Run request' }).click();
  await expect(page.locator('.kernel-request [role="status"]')).toContainText('jsonld');
});
