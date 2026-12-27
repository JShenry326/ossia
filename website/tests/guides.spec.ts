import { expect, test } from '@playwright/test';

const demo = '/cases/pdf-to-sheet-music/';

test('compare the original and both drafts, then play the published edition', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/zh/cases/');
  await page.locator('#fur-elise a[data-i18n="cases.demo"]').click();
  await expect(page).toHaveURL('/zh' + demo);
  await expect(page.locator('#site-navigation [aria-current]')).toHaveText('案例');
  await expect(
    page.locator('.request .speaker, .conversation [data-copy], .artifact figcaption, #review'),
  ).toHaveCount(0);
  await expect(page.locator('.listen')).toHaveText('体验完整乐谱');
  await expect(page.locator('.round:visible')).toHaveCount(4);
  for (const [index, name] of ['detail', 'audiveris', 'corrected'].entries()) {
    const image = page.locator('#step-' + (index + 1) + ' img:visible').last();
    await expect(image).toHaveAttribute('src', new RegExp(name));
    await expect(image).toBeVisible();
  }
  await page.goto('/zh' + demo + '#step-3');
  await page.locator('.language-trigger').click();
  await page.locator('[data-language=en]').click();
  await expect(page).toHaveURL(demo + '#step-3');
  await expect(page.locator('#step-3')).toBeVisible();
  const popup = page.waitForEvent('popup');
  await page.locator('.listen').click();
  const score = await popup;
  await expect(score).toHaveURL('/scores/fur-elise/');
  await expect(page).toHaveURL(demo + '#step-3');
  await score.close();
});

test('read the conversation continuously with inline scores', async ({ page }) => {
  await page.goto(demo);
  await expect(page.locator('.sequence, .transport, [data-step], [data-play]')).toHaveCount(0);
  await expect(page.locator('.round:visible')).toHaveCount(4);
  await expect(page.locator('.request')).toHaveCount(2);
  await expect(page.locator('.ossia code')).toHaveText([
    'ossia_guide',
    'ossia_model_services',
    'ossia_convert',
    'ossia_job',
    'ossia_convert',
  ]);
  const job = page.locator('#step-2 .activity').last();
  await job.locator('summary').click();
  await expect(job.locator('p')).toContainText('11–15');
  await expect(page.locator('.answer table')).toContainText('All 8 pitches match');
  const messages = page.locator('.round .request, .round .answer, .round .artifact figure:visible');
  await expect(messages).toHaveCount(9);
  expect(
    await messages.evaluateAll((nodes) =>
      nodes.every(
        (node, i) =>
          !i || node.getBoundingClientRect().top > nodes[i - 1]!.getBoundingClientRect().top,
      ),
    ),
  ).toBe(true);
});

test('read localized cases on a narrow phone and reach the corresponding score', async ({
  page,
}) => {
  test.setTimeout(60000);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.setViewportSize({ width: 320, height: 780 });
  for (const prefix of ['/zh', '']) {
    await page.goto(prefix + '/cases/');
    await expect(page.locator('.case-copy a[href*="/scores/"]')).toHaveCount(0);
    const paths = await page
      .locator('.case-guide[href^="./"]')
      .evaluateAll((links) => links.map((el) => (el as HTMLAnchorElement).pathname));
    expect(paths).toHaveLength(10);
    await expect(
      page.locator('.cases-list > .featured-case:first-child [data-i18n="cases.demo"]'),
    ).toHaveCount(4);
    for (const path of paths) {
      await page.goto(path);
      await expect(
        page.locator(
          '.guide-setting,.variants,.view-options,.conversation button,.answer [data-lightbox],.answer a:has(img)',
        ),
      ).toHaveCount(0);
      if (path.endsWith('/image-to-sheet-music/')) {
        const attachment = page.locator('.request .image-attachment');
        await attachment.click();
        await expect(page.locator('dialog img')).toHaveAttribute('src', /nowell.*jpg/);
        await page.keyboard.press('Escape');
      }
      const score = page.locator('.listen');
      await expect(score).toHaveAttribute('target', '_blank');
      await expect(score).toHaveAttribute('rel', 'noopener');
      if (path.endsWith(demo)) {
        await expect(page.locator('.round img:visible')).toHaveCount(5);
        expect(
          await page
            .locator('.conversation')
            .evaluate((el) => el.scrollWidth <= el.clientWidth + 1),
        ).toBe(true);
      } else {
        const preview = page.locator('.preview');
        const href = await score.evaluate((el) => new URL((el as HTMLAnchorElement).href).pathname);
        expect(href.startsWith(prefix + '/scores/')).toBe(true);
        const src = await preview
          .locator('img')
          .evaluate((el) => new URL((el as HTMLImageElement).src).pathname);
        expect(src).toBe(href.slice(prefix.length) + 'preview.svg');
        const activity = page.locator('.activity').first();
        await activity.locator('summary').click();
        await expect(activity.locator('p')).toBeVisible();
        expect(
          await page.evaluate(
            () => document.documentElement.scrollWidth <= document.documentElement.clientWidth,
          ),
        ).toBe(true);
      }
      expect(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= document.documentElement.clientWidth,
        ),
      ).toBe(true);
    }
  }
});

test('preserve bookmarks and navigate FAQ sections', async ({ page }) => {
  await page.goto('/zh/guides/pdf-to-sheet-music/?from=link#step-3');
  await expect(page).toHaveURL('/zh' + demo + '?from=link#step-3');
  await expect(page.locator('#step-3')).toBeVisible();
  await page.goto('/zh/download/#omr');
  await expect(page).toHaveURL('/zh/faq/#omr');
  await expect(page.locator('#omr')).toBeInViewport();
  await page.goto('/zh/faq/#agent-not-detected');
  await expect(page.locator('#agent-not-detected p')).toBeVisible();
  await expect(page.getByRole('searchbox')).toHaveCount(0);
  await expect(page.locator('.faq figcaption')).toHaveCount(0);
  await expect(page.locator('.faq [data-lightbox]')).toHaveCount(3);
  for (const id of ['install', 'use']) {
    await expect(page.locator('#' + id)).toHaveCSS('border-bottom-width', '0px');
  }
  await expect(page.locator('.manual-nav a')).toHaveCount(6);
  await page.locator('.manual-nav a[href="#install"]').click();
  await page.locator('#install #updates summary').click();
  await expect(page.locator('#updates img')).toBeVisible();
  await expect(page.locator('#updates')).toBeInViewport();
  for (const [hash, id] of [
    ['pdf-images', 'omr'],
    ['audio', 'audio-transcription'],
    ['omr', 'omr'],
    ['audio-transcription', 'audio-transcription'],
  ]) {
    await page.goto('/zh/faq/#' + hash);
    await expect(page.locator('#transcription #' + id + ' img')).toBeVisible();
    await expect(page).toHaveURL('/zh/faq/#' + hash);
  }
  await page.goto('/download/#guide');
  await expect(page.locator('#guide')).toHaveText('Installation guide');
  await expect(page.locator('#faq,#updates,#omr,#audio-transcription')).toHaveCount(0);
});

for (const prefix of ['/zh', '']) {
  test('help topics, bookmarks and mobile layout at ' + prefix + '/faq/', async ({ page }) => {
    await page.goto(prefix + '/faq/');
    await expect(page.locator('h1')).toHaveText(prefix ? '使用帮助' : 'Ossia Help');
    const active = page.locator('.manual-nav [aria-current="location"]');
    await expect(active).toHaveAttribute('href', '#install');
    const counts = await page
      .locator('.manual-body section')
      .evaluateAll((sections) =>
        sections.map((section) => section.querySelectorAll('details').length),
      );
    expect(counts).toEqual([5, 5, 4, 4, 3, 3]);
    await page.locator('.manual-nav a[href="#library"]').click();
    await expect(active).toHaveAttribute('href', '#library');
    await page.locator('#storage summary').click();
    await expect(page).toHaveURL(prefix + '/faq/#storage');
    await page.reload();
    await expect(page.locator('#storage p')).toBeVisible();
    await page.setViewportSize({ width: 320, height: 680 });
    await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
    await expect(active).toHaveAttribute('href', '#privacy');
    expect(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= document.documentElement.clientWidth,
      ),
    ).toBe(true);
    await page.goto(prefix + '/faq/#omr');
    await page.locator('#omr a[href*="pdf-to-sheet-music"]').click();
    await expect(page).toHaveURL(prefix + demo);
  });
}

test('check availability with the localized library prompt', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', {
      value: {
        async writeText(text: string) {
          document.body.dataset.copied = text;
        },
      },
    });
  });
  for (const [prefix, title, prompt] of [
    ['/zh', '首次安装说明', '/ossia 检查 Ossia 的可用性，然后列出乐谱库。'],
    [
      '',
      'First-time installation',
      '/ossia Check whether Ossia is available, then list the scores in my library.',
    ],
  ] as const) {
    await page.goto(prefix + '/download/#verify');
    await expect(page.locator('.manual-head .callout strong')).toHaveText(title);
    await expect(page.locator('.manual-nav [aria-current]')).toHaveAttribute('href', '#verify');
    const heading = prefix ? '验证可用' : 'Check availability';
    await expect(page.locator('#verify h3')).toHaveText(heading);
    await expect(page.locator('.manual-nav [href="#verify"]')).toHaveText(heading);
    await expect(page.locator('#verify a')).toHaveCount(0);
    await page.locator('#verify button').click();
    await expect(page.locator('body')).toHaveAttribute('data-copied', prompt);
  }
});
