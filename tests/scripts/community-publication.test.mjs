import { execFileSync } from 'node:child_process';
import { generateKeyPairSync } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { resolve, join } from 'node:path';

import { PNG } from 'pngjs';
import { expect, test } from 'vite-plus/test';

import { compile, png, signed, digest } from '../../scripts/community/manifest.mjs';

const link = {
  id: 'site',
  type: 'link',
  title: { 'en-US': 'Site', 'zh-CN': '官网' },
  url: 'https://example.org/',
  label: 'Site',
};
const config = (revision, channel = link) => ({ schemaVersion: 1, revision, channels: [channel] });
const mock = `
import COS from '${import.meta.resolve('cos-nodejs-sdk-v5')}';
const objects = new Map([['community/community.json', process.env.MIRROR]]);
COS.prototype.getObject = async ({Key}) => {
 const stored=objects.get(Key);
 if(stored==='denied') throw Object.assign(new Error('AccessDenied'),{statusCode:403});
 if(!stored) throw Object.assign(new Error('missing'),{statusCode:404,code:'NoSuchKey'});
 return {Body:Buffer.from(stored)};
};
COS.prototype.putObject = async ({Key,Body}) => {objects.set(Key,process.env.CORRUPT?'wrong':Body);};
globalThis.fetch=async (url)=>{throw new Error('Unexpected public request: '+url);};`;
function fixture({ onTestFinished }) {
  const cwd = mkdtempSync(join(tmpdir(), 'ossia-community-'));
  onTestFinished(() => rmSync(cwd, { recursive: true, force: true }));
  const git = (...args) => execFileSync('git', args, { cwd, stdio: 'pipe' });
  const file = (path) => join(cwd, path);
  git('init', '-q', '-b', 'main');
  git('remote', 'add', 'origin', cwd);
  for (const dir of ['community/images', 'scripts/community', '.github/workflows'])
    mkdirSync(file(dir), { recursive: true });

  writeFileSync(file('.github/workflows/pages.yml'), '');
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const pem = publicKey.export({ type: 'spki', format: 'pem' });
  writeFileSync(file('community/public.pem'), pem);
  function commit(data, withPublisher = true) {
    if (withPublisher) writeFileSync(file('scripts/community/publish.mjs'), '');
    writeFileSync(file('community/community.json'), JSON.stringify(data));
    git('add', 'community', 'scripts', '.github');
    git('-c', 'user.name=Test', '-c', 'user.email=test@example.org', 'commit', '-qm', 'fixture');
  }
  const envelope = (data) => signed(compile(data, file('community')), privateKey, pem);
  const build = (action = 'build', extra = {}) =>
    execFileSync(
      process.execPath,
      [
        '--import',
        'data:text/javascript,' + encodeURIComponent(mock),
        resolve('scripts/community/publish.mjs'),
        action,
      ],
      {
        cwd,
        stdio: 'pipe',
        env: {
          ...process.env,
          GITHUB_ACTIONS: 'true',
          PAGES_SHA: git('rev-parse', 'HEAD').toString().trim(),
          MIRROR: '',
          OSSIA_RELEASES_PREFIX: '',
          OSSIA_RELEASES_BUCKET: 'test',
          OSSIA_RELEASES_REGION: 'test',
          OSSIA_RELEASES_SECRET_ID: 'test',
          OSSIA_RELEASES_SECRET_KEY: 'test',
          ...extra,
          OSSIA_COMMUNITY_SIGNING_KEY: privateKey.export({ type: 'pkcs8', format: 'pem' }),
        },
      },
    );
  return { file, commit, envelope, build, head: () => git('rev-parse', 'HEAD').toString().trim() };
}

test('Pages publishes using only Git history and deployment records', (ctx) => {
  const { commit, build, head } = fixture(ctx);
  commit(config(1));
  const previous = head();
  commit(config(2));
  build('build', { PAGES_SHA: previous });
  expect(() => build('build', { PAGES_SHA: 'a'.repeat(40) })).toThrow(/Pages deployment/);
  expect(() => build('build', { PAGES_SHA: '' })).toThrow(/Pages deployment/);
});

test('mirror rejects a stale deployment or changed Pages artifact before upload', (ctx) => {
  const { commit, build, head, file, envelope } = fixture(ctx);
  commit(config(1));
  const previous = head();
  commit(config(2));
  build();
  const path = file('website/dist/community/community.json');
  const sha = digest(readFileSync(path));
  expect(() => build('mirror', { PAGES_SHA: previous, COMMUNITY_SHA: sha })).toThrow(
    /Pages deployment/,
  );
  writeFileSync(path, envelope(config(1)));
  expect(() => build('mirror', { COMMUNITY_SHA: sha })).toThrow(/artifact/);
});

test('revision one can launch after a higher unpublished draft', (ctx) => {
  const { commit, build } = fixture(ctx);
  commit(config(3), false);
  commit(config(1));
  build('build', { PAGES_SHA: 'initial' });
});

test('publication checks all prior revisions without network reads', (ctx) => {
  const { commit, build } = fixture(ctx);
  for (const revision of [10, 1, 2]) commit(config(revision));
  expect(() => build()).toThrow(/revision/i);
});
test(
  'publication verifies COS revisions and permits identical partial retries',
  { timeout: 20000 },
  (ctx) => {
    const { commit, build, envelope } = fixture(ctx);
    commit(config(10));
    const same = envelope(config(10));
    const old = envelope(config(9));
    const newer = envelope(config(11));
    build();
    const mirror = (data, extra) =>
      build('mirror', { COMMUNITY_SHA: digest(same), MIRROR: data, ...extra });
    expect(() => mirror(newer)).toThrow(/revision/i);
    expect(() => mirror(envelope(config(10, { ...link, label: 'Other' })))).toThrow(/revision/i);
    expect(() => mirror(JSON.stringify({ ...JSON.parse(same), signature: 'wrong' }))).toThrow(
      /signature/i,
    );
    expect(() => mirror('denied')).toThrow(/AccessDenied/);
    expect(() => mirror(old, { CORRUPT: '1' })).toThrow(/Unexpected COS/);
    mirror('');
    mirror(old);
    mirror(same);
  },
);
test('a clean Pages build retains the previous QR after replacement', (ctx) => {
  const { commit, build, file } = fixture(ctx);
  function invite(revision, expiresAt) {
    const bytes = PNG.sync.write(new PNG({ width: 24 + revision, height: 24, fill: true }));
    const image = png(bytes);
    writeFileSync(file('community/' + image), bytes);
    commit(config(revision, { type: 'qrcode', id: 'group', title: link.title, image, expiresAt }));
    return image;
  }
  const expired = invite(1, '2000-01-01T00:00:00Z');
  const previous = invite(2, new Date(Date.now() + 86400000).toISOString());
  const current = invite(3);
  build();
  const output = (path) => file('website/dist/community/' + path);
  const COMMUNITY_SHA = digest(readFileSync(output('community.json')));
  build('mirror', { COMMUNITY_SHA });
  writeFileSync(output(current), readFileSync(output(previous)));
  expect(() => build('mirror', { COMMUNITY_SHA })).toThrow(/artifact/);
  build();
  expect(existsSync(output(expired))).toBe(false);
  for (const path of [previous, current]) expect(png(readFileSync(output(path)))).toBe(path);
  writeFileSync(file('community/' + previous), readFileSync(output(current)));
  expect(() => build()).toThrow(/Invalid image/);
});
test('URL changes also update address labels but preserve custom labels', (ctx) => {
  const { file, commit } = fixture(ctx);
  commit(config(1, { ...link, label: 'https://example.org' }));
  const update = () =>
    execFileSync(
      process.execPath,
      [resolve('scripts/community/cli.mjs'), 'update', 'site', '--url', 'https://new.example.org/'],
      { cwd: file('.') },
    );
  const label = () =>
    JSON.parse(compile(JSON.parse(readFileSync(file('community/community.json'))))).channels[0]
      .label;
  update();
  expect(label()).toBe('https://new.example.org');
  commit(config(3));
  update();
  expect(label()).toBe('Site');
});

test('Pages builds without contacting the domestic mirror', (ctx) => {
  const { commit, build } = fixture(ctx);
  commit(config(1));
  build('build', { MIRROR: 'denied' });
});

test(
  'sync follows the last successful mirror deployment across unrelated pushes',
  { timeout: 20000 },
  (ctx) => {
    const { commit, build, head, file } = fixture(ctx);
    commit(config(1));
    const previous = head();
    const plan = (sha, force = false) =>
      build('plan', { MIRROR_SHA: sha, FORCE_SYNC: String(force) })
        .toString()
        .trim();
    expect(plan('')).toBe('true');
    expect(plan(previous)).toBe('false');
    expect(plan(previous, true)).toBe('true');
    expect(plan('a'.repeat(40))).toBe('true');
    writeFileSync(file('community/README.md'), 'Unrelated docs');
    commit(config(1));
    expect(plan(previous)).toBe('false');
    commit(config(2));
    expect(plan(previous)).toBe('true');
    expect(plan(head())).toBe('false');
    const synced = head();
    writeFileSync(file('scripts/community/manifest.mjs'), 'export {}');
    commit(config(2));
    expect(plan(synced)).toBe('true');
  },
);
