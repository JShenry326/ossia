import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { basename, dirname } from 'node:path';

import { parse } from 'parse5';
import { build } from 'vite-plus';
import { beforeAll, test } from 'vite-plus/test';

let files;

// Build all localized pages and score previews once for the entire suite.
beforeAll(async () => {
  const { output } = await build({ root: 'website', logLevel: 'silent', build: { write: false } });
  files = new Map(output.map((file) => [file.fileName, file]));
}, 60_000);

function elements(node, tag) {
  const matches =
    node.tagName === tag
      ? [Object.fromEntries(node.attrs.map(({ name, value }) => [name, value]))]
      : [];
  return matches.concat((node.childNodes ?? []).flatMap((child) => elements(child, tag)));
}

test('the home page links to a catalog of self-contained scores', async () => {
  const html = (path) => parse(String(files.get(path).source), { scriptingEnabled: false });
  const site = new URL('https://example.org/subdirectory/');
  const links = elements(html('index.html'), 'a');
  assert.ok(links.some((link) => link['data-nav'] === 'scores' && link.href === './scores/'));
  assert.ok(links.some((link) => link.class?.includes('button') && link.href === './scores/'));
  assert.ok(!files.has('scores/_viewer/index.html'));
  const catalog = html('scores/index.html');
  const cards = elements(catalog, 'a').filter((link) => link.class === 'score');
  assert.ok(cards.length > 1);
  const previews = elements(catalog, 'img').filter((img) => img.loading === 'lazy');
  assert.equal(previews.length, cards.length);
  const instruments = new Set();
  for (const [i, card] of cards.entries()) {
    const page = new URL(card.href, new URL('scores/', site));
    const preview = new URL(previews[i].src, new URL('scores/', site));
    assert.equal(preview.pathname, page.pathname + 'preview.svg');
    const directory = page.pathname.slice(site.pathname.length);
    const thumbnail = files.get(directory + 'preview.svg').source;
    assert.doesNotMatch(thumbnail, /data-ossia-/);
    assert.ok(
      thumbnail.length < (await readFile('website/public/' + directory + 'pages/1.svg')).length,
    );
    const entry = html(directory + 'index.html');
    const manifest = JSON.parse(
      await readFile('website/public/' + directory + 'manifest.json', 'utf8'),
    );
    for (const instrument of manifest.instruments) instruments.add(instrument);
    assert.equal(elements(entry, 'h1').length, 1);
    assert.ok(files.get('zh/' + directory + 'index.html').source.includes(manifest.title.zh));
    assert.equal(
      elements(entry, 'link').find((link) => link.rel === 'canonical').href,
      'https://ossia.apporz.com/' + directory,
    );
    const modules = elements(entry, 'script').filter((script) => script.type === 'module');
    assert.ok(modules.length);
    for (const { src } of modules) {
      const module = new URL(src, page);
      assert.equal(module.origin, site.origin);
      assert.ok(files.has(module.pathname.slice(site.pathname.length)));
    }
    assert.equal(elements(entry, 'audio').length, 0);
  }
  assert.ok(![...files.keys()].some((file) => file.endsWith('.ly')));
  const audio = JSON.parse(Buffer.from(files.get('audio/manifest.json').source).toString());
  assert.deepEqual(new Set(Object.keys(audio.instruments)), instruments);
  for (const bank of Object.values(audio.instruments)) {
    assert.ok(bank.samples.length);
    if (bank.notice) assert.ok(files.has('audio/' + bank.notice));
    for (const sample of bank.samples) {
      assert.ok(files.has('audio/' + sample.ogg));
      assert.ok(files.has('audio/' + sample.mp3));
    }
  }
});

test('every website translation has a binding and both languages', async () => {
  const messages = JSON.parse(await readFile('website/assets/translations.json', 'utf8'));
  const referenced = new Set();
  let mains = 0;
  function visit(node) {
    if (node.tagName === 'main') mains++;
    for (const attribute of node.attrs ?? []) {
      if (['data-i18n', 'data-i18n-alt', 'data-i18n-aria-label'].includes(attribute.name)) {
        referenced.add(attribute.value);
        const message = messages[attribute.value];
        assert.ok(message, `Missing translation: ${attribute.value}`);
        assert.ok(message.en && message.zh, `Incomplete translation: ${attribute.value}`);
      }
    }
    for (const child of node.childNodes ?? []) visit(child);
  }
  for (const name of [
    'index.html',
    'cases/index.html',
    'faq/index.html',
    'scores/index.html',
    'download/index.html',
  ]) {
    const entry = files.get(name);
    assert.ok(entry, name);
    mains = 0;
    visit(parse(String(entry.source)));
    assert.equal(mains, 1, name);
  }
  const compare = (a, b) => a.localeCompare(b);
  assert.deepEqual([...referenced].sort(compare), Object.keys(messages).sort(compare));
});

test('the website publishes the complete setup Skill at its root', async () => {
  const path = 'skills/ossia-setup/SKILL.md';
  const source = await readFile(path);
  const skill = files.get('SETUP.md');
  assert.equal(skill?.type, 'asset');
  const translations = JSON.parse(await readFile('website/assets/translations.json', 'utf8'));
  for (const prompt of Object.values(translations['setup.prompt'])) {
    assert.ok(prompt.includes(`https://ossia.apporz.com/${skill.fileName}`));
  }
  const published = Buffer.from(skill.source);
  assert.deepEqual(published, source);
  const [header, body] = published.toString('utf8').split('\n---\n');
  assert.ok(body && header.startsWith('---\n'));
  assert.ok(header.split('\n').includes(`name: ${basename(dirname(path))}`));
});
