import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

import { expect, test, type Page } from '@playwright/test';
import { unzipSync } from 'fflate';

const slug = 'fur-elise';
const url = '/scores/' + slug + '/';
const session: ReturnType<Crypto['randomUUID']> = 'ea9656fb-87f7-4665-8dbc-7250252aecf8';
function importEndpoint(id: string) {
  return 'http://127.0.0.1:3213/v1/import/' + createHash('sha256').update(id).digest('hex');
}
const endpoint = importEndpoint(session);
const hello = {
  session,
  importProtocol: 1,
  scorePackageVersion: 2,
  supportedSnapshotVersions: [1],
  existing: false,
};

// The first launch keeps polling while the dialog is open. Only the next
// launch should receive the simulated desktop response.
async function mockRetry(page: Page, status: 200 | 426) {
  const retrySession: ReturnType<Crypto['randomUUID']> = '96d8f891-ef9b-45db-838a-df985391bc41';
  await page.route(importEndpoint(retrySession), (route) =>
    route.fulfill({ status, json: { ...hello, session: retrySession, existing: status === 200 } }),
  );
  await page.evaluate((id) => {
    crypto.randomUUID = () => id;
  }, retrySession);
}

async function open(page: Page, enable = true) {
  if (!enable) {
    await page.route(url + 'manifest.json', async (route) => {
      const json = await (await route.fetch()).json();
      delete json.import;
      await route.fulfill({ json });
    });
  }
  await page.addInitScript(
    ({ session }) => {
      if (typeof crypto.randomUUID === 'function') crypto.randomUUID = () => session;
      HTMLAnchorElement.prototype.click = function () {
        if (this.protocol !== 'ossia:') return HTMLElement.prototype.click.call(this);
        document.body.dataset.open = this.href;
      };
    },
    { session },
  );
  await page.goto('/zh' + url);
  await expect(page.locator('.page-host[data-page="1"] .overlay')).toHaveClass(/interactive/);
  const button = page.locator('.open-in-ossia');
  if (enable) await button.click();
  return button;
}

test('no desktop action without permission to distribute source', async ({ page }) => {
  await expect(await open(page, false)).toHaveCount(0);
  await page.locator('.topbar-export').click();
  await expect(page.locator('.export-format[aria-pressed=true]')).toContainText('PDF');
  await expect(page.locator('.export-format').filter({ hasText: 'Ossia' })).toHaveCount(0);
});

test('export downloads the published Ossia package with the chosen name', async ({ page }) => {
  await page.goto('/zh' + url);
  await page.locator('.topbar-export').click();
  const dialog = page.locator('.export-dialog');
  await expect(dialog.locator('.export-format[aria-pressed=true]')).toContainText('Ossia');
  await expect(dialog.getByText('在线版本')).toHaveCount(0);
  await expect(dialog.getByRole('checkbox')).toHaveCount(2);
  await expect(dialog.getByLabel('包含标注')).not.toBeChecked();
  await expect(dialog.getByLabel('包含绘图')).not.toBeChecked();
  const name = dialog.getByLabel('文件名');
  await name.fill('  ');
  await expect(dialog.locator('.export-submit')).toBeDisabled();
  await name.fill('我的练习');
  const pending = page.waitForEvent('download');
  await dialog.locator('.export-submit').click();
  const file = await pending;
  expect(file.suggestedFilename()).toBe('我的练习.ossia');
  expect(new URL(file.url()).pathname).toBe(url + 'score.ossia');
  expect(readFileSync(await file.path())).toEqual(
    readFileSync(new URL('../public/scores/fur-elise/score.ossia', import.meta.url)),
  );
  await dialog.locator('.export-format').filter({ hasText: 'PDF' }).click();
  await expect(dialog.locator('.export-submit')).toBeDisabled();
  await page.keyboard.press('Escape');
  await page.locator('.topbar-export').click();
  await expect(dialog.locator('.export-format[aria-pressed=true]')).toContainText('PDF');
});

async function seedPractice(page: Page) {
  const manifest = JSON.parse(
    readFileSync(new URL('../public/scores/fur-elise/manifest.json', import.meta.url), 'utf8'),
  );
  await page.addInitScript(
    ({ revision, sourceHash }) => {
      const key = 'public:fur-elise:' + revision;
      localStorage.setItem(
        'ossia:tempo:v1:public:fur-elise',
        JSON.stringify({ rate: 0.75, bpm: 91, visual: true }),
      );
      localStorage.setItem(
        'ossia:drawing:' + key,
        JSON.stringify({
          revision: 1,
          strokes: [{ page: 1, width: 0.002, color: 'red', points: [{ x: 0.2, y: 0.4 }] }],
        }),
      );
      localStorage.setItem(
        'ossia:annotations:' + key,
        JSON.stringify([
          {
            id: 'n1',
            text: 'test',
            targets: [
              {
                kind: 'measure',
                locator: { measureStart: 1, measureEnd: 1, staffIndex: 0, voice: null },
              },
            ],
            boxes: [],
          },
        ]),
      );
      localStorage.setItem('ossia:minimap:fur-elise', 'true');
      localStorage.setItem('ossia:reverb:public:fur-elise', 'church');
      localStorage.setItem(
        'ossia:loop:v1:' + key,
        JSON.stringify({ sourceHash, active: false, first: [0, 1, 1], last: [1, 2, 2] }),
      );
    },
    { revision: manifest.revision, sourceHash: manifest.render.manifest.sourceHash },
  );
  return manifest;
}

test('Ossia export attaches only checked marks from this browser and can retry a stale package', async ({
  page,
}) => {
  await seedPractice(page);
  await page.goto('/zh' + url);
  await page.locator('.topbar-export').click();
  const dialog = page.locator('.export-dialog');
  const submit = dialog.locator('.export-submit');
  const annotations = dialog.getByLabel('包含标注');
  const drawing = dialog.getByLabel('包含绘图');
  await dialog.getByLabel('文件名').fill('我的练习');
  await annotations.check();
  const downloads: string[] = [];
  page.on('download', (download) => downloads.push(download.suggestedFilename()));
  await page.route('**/score.ossia?*', (route) => route.fulfill({ body: 'stale' }), { times: 1 });
  await submit.click();
  await expect(dialog.getByRole('alert')).toBeVisible();
  expect(downloads).toEqual([]);
  await expect(annotations).toBeChecked();
  const original = unzipSync(
    readFileSync(new URL('../public/scores/fur-elise/score.ossia', import.meta.url)),
  );
  const json = (bytes: Uint8Array) => JSON.parse(new TextDecoder().decode(bytes));
  for (const [notes, ink] of [
    [true, false],
    [false, true],
    [true, true],
  ] as const) {
    await annotations.setChecked(notes);
    await drawing.setChecked(ink);
    const pending = page.waitForEvent('download');
    await submit.click();
    const file = await pending;
    expect(file.suggestedFilename()).toBe('我的练习.ossia');
    expect(file.url()).toMatch(/^blob:/);
    const files = unzipSync(readFileSync(await file.path()));
    expect(files['score.ly']).toEqual(original['score.ly']);
    expect(json(files['manifest.json']!)).toEqual({
      ...json(original['manifest.json']!),
      ...(notes ? { annotations: true } : {}),
      ...(ink ? { drawing: true } : {}),
    });
    expect(Object.keys(files).sort()).toEqual(
      [
        'manifest.json',
        'score.ly',
        ...(notes ? ['annotations.json'] : []),
        ...(ink ? ['drawing.json'] : []),
      ].sort(),
    );
    if (notes)
      expect(json(files['annotations.json']!)).toMatchObject({
        annotations: [{ id: 'n1', text: 'test' }],
      });
    if (ink)
      expect(json(files['drawing.json']!)).toEqual([
        { page: 1, width: 0.002, color: 'red', points: [{ x: 0.2, y: 0.4 }] },
      ]);
  }
  await page.keyboard.press('Escape');
  await page.locator('.topbar-export').click();
  await expect(annotations).toBeChecked();
  await expect(drawing).toBeChecked();
});

test('desktop negotiates and receives practice state once, subsequent opens skip upload', async ({
  page,
}) => {
  const manifest = await seedPractice(page);
  let existing = false;
  const posts: unknown[] = [];
  await page.route(endpoint, async (route) => {
    if (route.request().method() === 'GET') {
      await route.fulfill({ json: { ...hello, existing } });
    } else {
      posts.push(route.request().postDataJSON());
      existing = true;
      await route.fulfill({ json: { ok: true } });
    }
  });
  const button = await open(page);
  await expect(page.locator('body')).toHaveAttribute(
    'data-open',
    'ossia://import/fur-elise?v=1&session=' + session + '&revision=' + manifest.revision,
  );
  await expect(button).toBeEnabled();
  expect(posts).toMatchObject([
    {
      v: 1,
      slug,
      revision: manifest.revision,
      snapshot: {
        sourceHash: manifest.render.manifest.sourceHash,
        geometryHash: expect.stringMatching(/^[a-f0-9]{64}$/),
        tempo: { rate: 0.75, bpm: 91, visual: true, reverb: 'church' },
        minimap: true,
        loop: { active: false, first: [0, 1, 1], last: [1, 2, 2] },
        annotations: [{ text: 'test' }],
        drawing: { strokes: [{ width: 0.002, color: 'red' }] },
      },
    },
  ]);
  await button.click();
  await expect(button).toBeEnabled();
  expect(posts).toHaveLength(1);
  await expect(page.locator('dialog[open]')).toHaveCount(0);
  const play = page.locator('.score-playback-toggle');
  await play.click();
  await expect(button).toBeVisible();
  await play.click();
  await expect(button).toBeVisible();
  await page.getByRole('button', { name: '全屏', exact: true }).click();
  await expect(button).toBeVisible();
});

test('untrusted listener receives no practice state and manual download uses the public file', async ({
  page,
}) => {
  const methods: string[] = [];
  await page.route(endpoint, async (route) => {
    methods.push(route.request().method());
    await route.fulfill({ json: { ...hello, session: 'wrong' } });
  });
  const requests: string[] = [];
  page.on('request', (request) => {
    const path = new URL(request.url()).pathname;
    if (path.endsWith('.ly') || path.endsWith('.ossia')) requests.push(path);
  });
  await open(page);
  const save = page.getByRole('link', { name: '下载乐谱文件' });
  await expect(page.getByRole('dialog', { name: '无法连接到 Ossia' })).toBeVisible();
  await expect(page.locator('.import-primary')).toHaveText('重试');
  expect(requests).toEqual([]);
  const published = readFileSync(
    new URL('../public/scores/fur-elise/score.ossia', import.meta.url),
  );
  const digest = createHash('sha256').update(published).digest('hex');
  await expect(save).toHaveAttribute(
    'href',
    new URL(url + 'score.ossia?v=' + digest, page.url()).href,
  );
  const download = page.waitForEvent('download');
  await save.click();
  const file = await download;
  expect(file.suggestedFilename()).toBe('致爱丽丝（WoO 59）.ossia');
  expect(readFileSync(await file.path())).toEqual(published);
  expect(methods).toEqual(['GET']);
  await expect(page.getByRole('dialog')).toBeHidden();
});

test('a desktop without package support is asked to update before sending practice data', async ({
  page,
}) => {
  await page.route(endpoint, async (route) => {
    expect(route.request().method()).toBe('GET');
    await route.fulfill({
      json: { session, importProtocol: 1, supportedSnapshotVersions: [1], existing: false },
    });
  });
  await open(page);
  await expect(page.getByRole('dialog', { name: '需要更新 Ossia' })).toBeVisible();
});

test('opening keeps a solid, stable button and prevents duplicate launches', async ({ page }) => {
  await page.route(endpoint, (route) => route.abort());
  const button = await open(page);
  await expect(button).toBeDisabled();
  await expect(button).toHaveCSS('opacity', '1');
  await expect(button).toHaveAccessibleName('正在打开…');
  await expect(button.locator('svg')).toBeVisible();
  const width = await button.evaluate((node) => getComputedStyle(node).width);
  await expect(button.locator('svg')).toHaveCSS('animation-name', 'score-playback-spin');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect(button.locator('svg')).toHaveCSS('animation-name', 'none');
  await expect(page.getByRole('dialog')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(button).toBeEnabled();
  await expect(button).toHaveAccessibleName('在 Ossia 中打开');
  await expect(button).toHaveCSS('width', width);
});

test('only a repeated unconfirmed launch offers offline import and dismissal resets it', async ({
  page,
}) => {
  await page.route(endpoint, (route) => route.abort());
  const button = await open(page);
  const dialog = page.locator('.import-dialog');
  const primary = dialog.locator('.import-primary');
  const secondary = dialog.locator('.import-link');
  await expect(primary).toBeVisible();
  await expect(primary).toHaveText('下载最新版 Ossia');
  await expect(secondary).toHaveText(['重新打开']);
  await secondary.click();
  await expect(dialog).toHaveAccessibleName('仍然无法打开？');
  await expect(primary).toBeVisible();
  await expect(primary).toHaveText('下载乐谱文件');
  await expect(secondary).toHaveText(['重试']);
  await expect(dialog.getByRole('link', { name: '下载乐谱文件' })).toBeVisible();
  await page.keyboard.press('Escape');
  await button.click();
  await expect(primary).toBeVisible();
  await expect(primary).toHaveText('下载最新版 Ossia');
  await expect(secondary).toHaveText(['重新打开']);
});

test('a retry can still confirm an incompatible app instead of offering an offline file', async ({
  page,
}) => {
  await page.route(endpoint, (route) => route.abort());
  await open(page);
  const again = page.getByRole('button', { name: '重新打开' });
  await expect(again).toBeVisible();
  await mockRetry(page, 426);
  await again.click();
  const dialog = page.getByRole('dialog', { name: '需要更新 Ossia' });
  await expect(dialog).toBeVisible();
  await expect(dialog.locator('.import-primary')).toHaveText('下载最新版 Ossia');
  await expect(dialog.locator('.import-link')).toHaveText(['重新打开']);
});

test('missing or old app shows a delayed install and update prompt', async ({ page }) => {
  await page.route(endpoint, (route) => route.abort());
  await open(page);
  await expect(page.locator('.import-dialog')).not.toBeVisible();
  await expect(page.getByRole('dialog', { name: '没有打开 Ossia？' })).toBeVisible();
  await expect(page.getByRole('link', { name: '下载最新版 Ossia' })).toHaveAttribute(
    'href',
    '../../download/',
  );
  await page.keyboard.press('Escape');
  await expect(page.locator('.open-in-ossia')).toBeEnabled();
});

test('newer unsupported protocol must not receive the snapshot', async ({ page }) => {
  await page.route(endpoint, async (route) => {
    expect(route.request().method()).toBe('GET');
    await route.fulfill({ json: { ...hello, importProtocol: 2 } });
  });
  await open(page);
  const dialog = page.getByRole('dialog', { name: '需要更新 Ossia' });
  await expect(dialog).toBeVisible();
  await expect(dialog.locator('.import-link')).toHaveText(['重新打开']);
  await dialog.getByText('重新打开').click();
  await expect(dialog.locator('.import-primary')).toHaveText('下载最新版 Ossia');
  await expect(dialog.locator('.import-link')).toHaveText(['重新打开']);
});

test('tablet copies the page link without launching the app', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'platform', { value: 'MacIntel' });
    Object.defineProperty(navigator, 'maxTouchPoints', { value: 5 });
    Object.defineProperty(navigator, 'clipboard', {
      value: {
        writeText: async (text: string) => {
          document.body.dataset.copied = text;
        },
      },
    });
  });
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page);
  await page.getByRole('button', { name: '复制乐谱链接' }).click();
  await expect(page.locator('body')).toHaveAttribute('data-copied', page.url());
  await expect(page.locator('body')).not.toHaveAttribute('data-open');
});

test('a slow cold start can still complete after showing the installation hint', async ({
  page,
}) => {
  let release!: () => void;
  const ready = new Promise<void>((resolve) => {
    release = resolve;
  });
  await page.route(endpoint, async (route) => {
    await ready;
    await route.fulfill({ json: { ...hello, existing: true } });
  });
  const button = await open(page);
  await expect(page.getByRole('dialog', { name: '没有打开 Ossia？' })).toBeVisible();
  release();
  await expect(button).toBeEnabled();
  await expect(page.locator('.import-dialog')).not.toBeVisible();
});

test('a rejected POST offers manual recovery without replaying the import', async ({ page }) => {
  const methods: string[] = [];
  await page.route(endpoint, async (route) => {
    const method = route.request().method();
    methods.push(method);
    await route.fulfill(method === 'GET' ? { json: hello } : { status: 500 });
  });
  await open(page);
  await expect(page.getByRole('dialog', { name: '未能导入乐谱' })).toBeVisible();
  await expect(page.locator('.import-primary')).toHaveText('重试');
  await expect(page.locator('.import-link')).toHaveText(['下载乐谱文件']);
  expect(methods).toEqual(['GET', 'POST']);
});

test('creates a fresh v4 session and verifies the handshake without crypto.randomUUID', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(crypto, 'randomUUID', { value: undefined });
  });
  const sessions: string[] = [];
  await page.route('http://127.0.0.1:3213/v1/import/*', async (route) => {
    const link = await page.locator('body').getAttribute('data-open');
    const token = new URL(link!).searchParams.get('session')!;
    expect(token).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    expect(route.request().url()).toBe(
      'http://127.0.0.1:3213/v1/import/' + createHash('sha256').update(token).digest('hex'),
    );
    sessions.push(token);
    await route.fulfill({ json: { ...hello, session: token, existing: true } });
  });
  const button = await open(page);
  await expect.poll(() => sessions.length).toBe(1);
  await button.click();
  await expect.poll(() => new Set(sessions).size).toBe(2);
  await expect(button).toBeEnabled();
  await expect(page.locator('.import-dialog')).toBeHidden();
});

test('installation dialog closes, reopens and retries without native dialog methods', async ({
  page,
}) => {
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.addInitScript(() => {
    for (const key of ['show', 'showModal', 'close'])
      Reflect.deleteProperty(HTMLDialogElement.prototype, key);
  });
  await page.route(endpoint, (route) => route.abort());
  const button = await open(page);
  const dialog = page.getByRole('dialog', { name: '没有打开 Ossia？' });
  await expect(dialog).toBeVisible();
  await expect(dialog).toHaveAttribute('data-dialog-fallback', '');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await button.click();
  await dialog.getByRole('button', { name: '关闭' }).click({ timeout: 5000 });
  await expect(dialog).toBeHidden();
  await button.click();
  await expect(dialog).toBeVisible();
  await mockRetry(page, 200);
  await dialog.getByRole('button', { name: '重新打开' }).click();
  await expect(button).toBeEnabled();
  await expect(page.locator('.import-dialog')).toBeHidden();
  await expect(page.locator('.import-dialog + .backdrop')).toHaveCount(0);
  expect(errors).toEqual([]);
});

test('v1 playback preferences distinguish an explicit dry mix from an unset room', async ({
  page,
}) => {
  const posts: unknown[] = [];
  await page.route(endpoint, async (route) => {
    if (route.request().method() === 'GET') return route.fulfill({ json: hello });
    posts.push(route.request().postDataJSON().snapshot);
    await route.fulfill({ json: { ok: true } });
  });
  await page.addInitScript(() => localStorage.setItem('ossia:reverb:public:fur-elise', 'off'));
  const button = await open(page);
  await expect(button).toBeEnabled();
  expect(posts).toHaveLength(1);
  expect(posts[0]).not.toHaveProperty('reverb');
  expect(posts[0]).toHaveProperty('tempo.reverb', null);
});
