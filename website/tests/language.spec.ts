import { expect, test } from '@playwright/test';

test('redirect only the Chinese landing visit, preserving attribution and history', async ({
  page,
}) => {
  await page.goto('/cases/');
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await page.goto('/?utm_source=wechat&x=a%2Bb#features', { waitUntil: 'commit' });
  await expect(page).toHaveURL('/zh/?utm_source=wechat&x=a%2Bb#features');
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh');
  await page.goBack();
  await expect(page).toHaveURL('/cases/');
  await page.locator('.brand').click();
  await expect(page).toHaveURL('/');
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
});

test('remember manual choices even when made on a different page', async ({ page }) => {
  await page.goto('/zh/');
  await page.locator('.language-trigger').click();
  await page.locator('[data-language=en]').click();
  await expect(page).toHaveURL('/');
  await page.goto('/?from=bookmark');
  await expect(page).toHaveURL('/?from=bookmark');
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await page.goto('/zh/download/');
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh');
  await page.locator('.language-trigger').click();
  await page.locator('[data-language=zh]').click();
  await page.goto('/', { waitUntil: 'commit' });
  await expect(page).toHaveURL('/zh/');
});

test('keep manual English navigation usable without site storage', async ({ page }) => {
  await page.addInitScript(() =>
    Object.defineProperty(window, 'localStorage', {
      get() {
        throw new DOMException('Blocked', 'SecurityError');
      },
    }),
  );
  await page.goto('/', { waitUntil: 'commit' });
  await expect(page).toHaveURL('/zh/');
  await page.locator('.language-trigger').click();
  await page.locator('[data-language=en]').click();
  await expect(page).toHaveURL('/');
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
});

test.describe('non-Chinese browser', () => {
  test.use({ locale: 'fr-FR' });
  test('default to English and honor an explicit Chinese preference', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
    await page.goto('/cases/');
    await page.locator('.language-trigger').click();
    await page.locator('[data-language=zh]').click();
    await expect(page).toHaveURL('/zh/cases/');
    await page.goto('/', { waitUntil: 'commit' });
    await expect(page).toHaveURL('/zh/');
    await page.goto('/scores/');
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  });
});
