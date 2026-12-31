import { expect, test } from '@playwright/test';

const score = '/scores?documentId=abc&view=page#bar-12';
const notice = '请换用新版浏览器';
const browsers = [
  'Mozilla/5.0 (Windows NT 6.1; Trident/7.0; rv:11.0) like Gecko',
  'Mozilla/5.0 Chrome/64.0 Safari/537.36 Edge/18.17763',
  'Mozilla/5.0 Chrome/84.0 Safari/537.36',
  'Mozilla/5.0 Chrome/93.0 Safari/537.36',
  'Mozilla/5.0 Chrome/93.0 Safari/537.36 Edg/93.0',
  'Mozilla/5.0 Gecko/20100101 Firefox/92.0',
  'Mozilla/5.0 (Macintosh) AppleWebKit/605.1.15 Version/16.3 Safari/605.1.15',
  'Mozilla/5.0 (iPhone; CPU iPhone OS 16_3 like Mac OS X) AppleWebKit/605.1.15 CriOS/110.0 Mobile/15E148 Safari/604.1',
  'Mozilla/5.0 (Windows NT 10.0; rv:78.0) Gecko/20100101 Firefox/78.0',
  'Mozilla/5.0 (Macintosh) AppleWebKit/605.1.15 Version/13.1 Safari/605.1.15',
  'Mozilla/5.0 (Linux; Android 8) Version/4.0 Chrome/76.0 Mobile Safari/537.36 MicroMessenger/8.0',
];

for (const userAgent of browsers) {
  test.describe(userAgent, () => {
    test.use({ userAgent });
    test('shows a browser notice before starting the app', async ({ page }) => {
      const api: string[] = [];
      page.on('request', (request) => {
        if (request.url().includes('/api/')) api.push(request.url());
      });
      await page.goto(score);
      await expect(page.getByRole('heading', { name: notice })).toBeVisible();
      await expect(page).toHaveURL(score);
      expect(api).toEqual([]);
    });
  });
}

test('a browser without hidden attribute reflection can still copy manually', async ({ page }) => {
  await page.addInitScript(() => {
    Reflect.deleteProperty(HTMLElement.prototype, 'hidden');
    Reflect.deleteProperty(window, 'ResizeObserver');
    Object.defineProperty(navigator, 'clipboard', { value: undefined });
    document.execCommand = () => false;
  });
  await page.goto(score);
  await page.getByRole('button', { name: '复制当前链接' }).click();
  const link = page.getByRole('textbox', { name: '当前链接' });
  await expect(link).toHaveValue(page.url());
  await expect(page.getByRole('status')).toContainText('手动复制');
  await expect(link).toBeFocused();
});

test('a limited embedded engine can still use the library when score APIs are missing', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Reflect.deleteProperty(window, 'IntersectionObserver');
  });
  await page.route('**/api/**', (route) => route.fulfill({ status: 503 }));
  await page.goto('/');
  await expect(page.locator('.library-shell')).toBeVisible();
  await page.goto(score);
  await expect(page.getByRole('heading', { name: notice })).toBeVisible();
});

test('copies the entire score URL and reports success after the write', async ({ page }) => {
  await page.addInitScript(() => {
    Reflect.deleteProperty(window, 'AbortController');
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText: async (url: string) => sessionStorage.setItem('copied', url) },
    });
  });
  await page.goto(score);
  await page.getByRole('button', { name: '复制当前链接' }).click();
  await expect(page.getByRole('status')).toContainText('链接已复制');
  expect(await page.evaluate(() => sessionStorage.getItem('copied'))).toBe(page.url());
});

test('a blocked clipboard write never claims success', async ({ page }) => {
  await page.addInitScript(() => {
    Reflect.deleteProperty(String.prototype, 'replaceAll');
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText: () => Promise.reject(new Error('denied')) },
    });
    document.execCommand = () => false;
  });
  await page.goto('/');
  await page.getByRole('button', { name: '复制当前链接' }).click();
  await expect(page.getByRole('status')).toContainText('手动复制');
});

test.describe('scripts disabled', () => {
  test.use({ javaScriptEnabled: false });
  test('provides a static explanation', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('noscript p').first()).toBeVisible();
    await expect(page.locator('body')).toContainText('请启用 JavaScript 后刷新页面。', {
      useInnerText: true,
    });
    await expect(page.getByRole('button', { name: '复制当前链接' })).toBeHidden();
  });
});

test('a failed app download offers retry without blaming the browser', async ({ page }) => {
  await page.route('**/src/library/index.tsx*', (route) => route.abort());
  await page.goto('/');
  await expect(page.getByRole('heading', { name: '页面加载失败' })).toBeVisible();
  await expect(page.getByText(notice)).toBeHidden();
  await page.unroute('**/src/library/index.tsx*');
  await page.route('**/api/**', (route) => route.fulfill({ status: 503 }));
  await page.getByRole('button', { name: '重新加载' }).click();
  await expect(page.locator('.library-shell')).toBeVisible();
  await expect(page.getByText('HTTP 503')).toBeVisible();
  await expect(page.getByText(notice)).toBeHidden();
});

test('a missing entry module offers a retry even before the app can run', async ({ page }) => {
  await page.route('**/src/browser.ts*', (route) => route.abort());
  await page.goto(score);
  await expect(page.getByRole('heading', { name: '页面加载失败' })).toBeVisible();
  await expect(page.getByText(notice)).toBeHidden();
});

test.describe('browser that only supports the library bundle', () => {
  test.use({ userAgent: 'Mozilla/5.0 Chrome/90.0 Safari/537.36' });
  test('keeps the library available and preserves the requested score link', async ({ page }) => {
    await page.route('**/api/**', (route) => route.fulfill({ status: 503 }));
    await page.goto('/');
    await expect(page.locator('.library-shell')).toBeVisible();
    await page.goto(score);
    await expect(page.getByRole('heading', { name: notice })).toBeVisible();
    await expect(page).toHaveURL(score);
  });
});

for (const shell of ['360SE', 'QQBrowser/13', 'MicroMessenger/8.0']) {
  test.describe(shell, () => {
    test.use({ userAgent: 'Mozilla/5.0 Version/4.0 Chrome/130.0 Safari/537.36 ' + shell });
    test('opens the library with a capable embedded browser', async ({ page }) => {
      await page.route('**/api/**', (route) => route.abort());
      await page.goto('/');
      await expect(page.locator('.library-shell')).toBeVisible();
      await expect(page.getByText(notice)).toBeHidden();
    });
  });
}
