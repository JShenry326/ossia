import { expect, test } from '@playwright/test';

const origin = 'https://ossia.apporz.com';

test.use({ javaScriptEnabled: false });

test('discover every localized page and read it without scripts', async ({ page, request }) => {
  const robots = await request.get('/robots.txt');
  expect(await robots.text()).toContain('Sitemap: ' + origin + '/sitemap.xml');
  const sitemap = await request.get('/sitemap.xml');
  const urls = await page.evaluate(
    (xml) => {
      const doc = new DOMParser().parseFromString(xml, 'application/xml');
      return Array.from(doc.querySelectorAll('urlset > url > loc'), (loc) => loc.textContent!);
    },
    await sitemap.text(),
  );
  const errors: string[] = [];
  page.on('response', (res) => {
    if (res.status() >= 400) errors.push(res.url());
  });
  const discovered = new Set<string>();
  for (const prefix of ['', '/zh']) {
    await page.goto(prefix + '/scores/');
    const paths = await page
      .locator('#site-navigation a, a.score')
      .evaluateAll((links) =>
        links.map((link) => new URL((link as HTMLAnchorElement).href).pathname),
      );
    for (const path of paths) discovered.add(origin + path);
    await page.goto(prefix + '/cases/');
    const articles = await page
      .locator('.case-guide[href^="./"]')
      .evaluateAll((links) =>
        links.map((link) => new URL((link as HTMLAnchorElement).href).pathname),
      );
    expect(articles.length).toBeGreaterThanOrEqual(4);
    for (const path of articles) discovered.add(origin + path);
  }
  expect(discovered.size).toBeGreaterThan(8);
  expect(urls.sort()).toEqual([...discovered].sort());
  const outputs = new Set<string>();
  const subjects = new Set<string>();
  for (const url of urls) {
    const path = new URL(url).pathname;
    const zh = path.startsWith('/zh/');
    const base = path.replace(/^\/zh\//, '/');
    const response = await page.goto(path);
    expect(response?.status(), path).toBe(200);
    const result = await page.evaluate(() => {
      const get = (selector: string) => document.querySelector(selector);
      return {
        lang: document.documentElement.lang,
        canonical: get('link[rel=canonical]')?.getAttribute('href'),
        alternates: Object.fromEntries(
          Array.from(document.querySelectorAll('link[hreflang]'), (l) => [
            l.getAttribute('hreflang'),
            l.getAttribute('href'),
          ]),
        ),
        title: document.title,
        ogTitle: get('meta[property="og:title"]')?.getAttribute('content'),
        description: get('meta[name=description]')?.getAttribute('content'),
        image: get('meta[property="og:image"]')?.getAttribute('content'),
        data: JSON.parse(get('script[type="application/ld+json"]')!.textContent!),
        headings: Array.from(document.querySelectorAll('h1'), (h) => (h as HTMLElement).innerText),
        text: document.body.innerText,
      };
    });
    expect(result.lang).toBe(zh ? 'zh' : 'en');
    expect(result.canonical).toBe(url);
    expect(result.alternates).toEqual({
      en: origin + base,
      'zh-Hans': origin + '/zh' + base,
      'x-default': origin + base,
    });
    expect(result.headings).toHaveLength(1);
    expect(result.headings[0]).toBeTruthy();
    expect(result.title).toBe(result.ogTitle);
    expect(result.image).toMatch(/^https:\/\/ossia\.apporz\.com\/assets\//);
    expect(result.description).toBeTruthy();
    expect(result.data.url).toBe(url);
    expect(result.data.description).toBe(result.description);
    expect(result.data.inLanguage).toBe(result.lang);
    if (base === '/') {
      expect(result.data['@type']).toBe('SoftwareApplication');
      expect(result.text).toContain(zh ? '用自然语言' : 'Create scores');
    } else if (base.startsWith('/cases/') && base !== '/cases/') {
      expect(result.data['@type']).toBe('TechArticle');
      const output = page.locator('a.listen');
      if (result.data.mentions) {
        const destination = new URL((await output.getAttribute('href'))!, url).href;
        expect(destination).toBe(result.data.mentions['@id']);
        expect(discovered.has(destination)).toBe(true);
        outputs.add(url + ' ' + destination);
      } else {
        await expect(output).toHaveCount(0);
      }
      expect(result.data.headline).toBe(result.headings[0]);
      expect(result.text).toContain(result.description);
      await expect(page.locator('#prompt')).not.toBeEmpty();
      if (base === '/cases/pdf-to-sheet-music/') {
        await expect(page.locator('.round:visible')).toHaveCount(4);
        await expect(page.locator('.round img:visible')).toHaveCount(5);
      } else {
        await expect(page.locator('.preview img')).toBeVisible();
        await expect(page.locator('.activity code').first()).toHaveText(/^ossia_/);
      }
    } else if (base === '/faq/') {
      expect(result.data['@type']).toBe('FAQPage');
      expect(result.data.mainEntity).toHaveLength(24);
      await expect(page.locator('details')).toHaveCount(24);
      for (const item of result.data.mainEntity) {
        await expect(page.getByText(item.name, { exact: true })).toHaveCount(1);
        await expect(page.getByText(item.acceptedAnswer.text, { exact: true })).toHaveCount(1);
      }
    } else if (base === '/cases/') {
      await expect(page.locator('.case-group:visible')).toHaveCount(4);
    } else if (base.startsWith('/scores/') && base !== '/scores/') {
      expect(result.data['@id']).toBe(url);
      await expect(page.locator('a[href*="/cases/"]')).toHaveCount(0);
      for (const article of result.data.subjectOf ?? []) {
        subjects.add(article.url + ' ' + url);
      }
      for (const edition of result.data.exampleOfWork.workExample ?? []) {
        expect(discovered.has(edition['@id'])).toBe(true);
        expect(new URL(edition['@id']).pathname.startsWith('/zh/')).toBe(zh);
        expect(edition['@id']).not.toBe(url);
      }
      if (base === '/scores/bach-bwv-846-jianpu/') {
        expect(result.title).toMatch(zh ? /巴赫.*BWV 846.*钢琴双手简谱/ : /BWV 846.*Bach.*Jianpu/);
        expect(result.data.exampleOfWork.composer.name).toContain(zh ? '巴赫' : 'Bach');
        expect(result.data.exampleOfWork.workExample).toEqual([
          { '@id': url.replace('846-jianpu', '846-harmony') },
        ]);
      }
      expect(result.data.exampleOfWork['@type']).toBe('MusicComposition');
      expect(result.text).toContain(result.description);
      expect(result.text).toContain(zh ? '循环练习' : 'loop a passage');
      expect(
        await page
          .locator('.score-summary img')
          .evaluate((img: HTMLImageElement) => img.naturalWidth),
      ).toBeGreaterThan(0);
      if (
        await page
          .locator('.score-summary img')
          .evaluate((img) => img.getBoundingClientRect().bottom > innerHeight)
      ) {
        const preview = page.locator('.score-summary img');
        await page.mouse.move(500, 400);
        await page.mouse.wheel(0, 2000);
        await expect
          .poll(async () => preview.evaluate((img) => img.getBoundingClientRect().bottom))
          .toBeLessThanOrEqual(page.viewportSize()!.height);
      }
    }
  }
  expect(subjects).toEqual(outputs);
  expect(errors).toEqual([]);
});
