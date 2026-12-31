import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { test } from 'vite-plus/test';

import { promote, validDocs } from '../../../scripts/ci/release-cache.mjs';
import { fileIdentity, sha256 } from '../../../scripts/docs/generate.mjs';

function temporary(context) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'ossia-release-'));
  context.onTestFinished(() => fs.rmSync(root, { recursive: true, force: true }));
  return root;
}

test('documentation reuse requires both the original manifest and every file', (context) => {
  const dir = temporary(context);
  const lock = { version: '2.27.6', formatVersion: 1, sha256: 'locked' };
  const db = path.join(dir, 'index.sqlite');
  const file = path.join(dir, 'manifest.json');
  fs.writeFileSync(db, 'good');
  const manifest = {
    version: lock.version,
    formatVersion: 1,
    archiveSha256: lock.sha256,
    ...fileIdentity(dir),
  };
  fs.writeFileSync(file, JSON.stringify(manifest));
  const digest = sha256(file);
  assert.equal(validDocs(dir, lock, digest), true);
  assert.equal(validDocs(dir, { ...lock, sha256: 'changed' }, digest), false);
  fs.writeFileSync(db, 'evil');
  assert.equal(validDocs(dir, lock, digest), false);
  fs.unlinkSync(db);
  assert.equal(validDocs(dir, lock, digest), false);
  fs.writeFileSync(db, 'good');
  fs.writeFileSync(file, JSON.stringify({ ...manifest, contentHash: 'wrong' }));
  assert.equal(validDocs(dir, lock, sha256(file)), false);
  fs.writeFileSync(file, JSON.stringify({ ...manifest, chapters: 0 }));
  assert.equal(validDocs(dir, lock, digest), false);
});

function makeTarget(root, arches) {
  const target = path.join(root, 'target');
  for (const arch of ['', ...arches]) {
    const release = path.join(target, arch, 'release');
    for (const name of [
      '.fingerprint/serde-123',
      'build/cc-abc',
      'deps/libserde-a.rlib',
      '.fingerprint/ossia-types-123',
      'build/ossia-desktop-ab/out/resources',
      'deps/libossia_desktop_lib.a',
      'deps/ossia_desktop-abc.exe',
      'deps/ossia_backend-1.d',
      'bundle/installer.exe',
      'ossia.exe',
    ]) {
      const file = path.join(release, name);
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.writeFileSync(file, 'data');
    }
  }
  return target;
}

test('only third-party Cargo dependencies cross checkouts for host and both targets', (context) => {
  const root = temporary(context);
  const slot = path.join(root, 'rust');
  const arches = ['arm', 'intel'];
  promote(makeTarget(root, arches), slot, 'new', arches);
  assert.equal(fs.readFileSync(path.join(slot, 'key'), 'utf8'), 'new');
  for (const arch of ['', ...arches]) {
    const release = path.join(slot, 'target', arch, 'release');
    assert.deepEqual(fs.readdirSync(release).sort(), ['.fingerprint', 'build', 'deps']);
    assert.deepEqual(fs.readdirSync(path.join(release, 'deps')), ['libserde-a.rlib']);
    assert.deepEqual(fs.readdirSync(path.join(release, 'build')), ['cc-abc']);
    assert.deepEqual(fs.readdirSync(path.join(release, '.fingerprint')), ['serde-123']);
  }
});

test('an incomplete pair cannot replace a verified snapshot', (context) => {
  const root = temporary(context);
  const slot = path.join(root, 'rust');
  fs.mkdirSync(slot);
  fs.writeFileSync(path.join(slot, 'key'), 'old');
  assert.throws(() => promote(makeTarget(root, ['arm']), slot, 'new', ['arm', 'intel']), {
    code: 'ENOENT',
  });
  assert.equal(fs.readFileSync(path.join(slot, 'key'), 'utf8'), 'old');
});
