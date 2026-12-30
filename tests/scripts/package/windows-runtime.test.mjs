import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { test, vi } from 'vite-plus/test';

import { sha256, verifyTree, writeInventory } from '../../../scripts/engine/engine.mjs';
import {
  checkRuntimeCompatibility,
  stageWindowsRuntime,
  windowsRuntimeIdentity,
  verifyWindowsRuntime,
  checkDependencies,
} from '../../../scripts/package/windows-runtime.mjs';

const dlls = ['msvcp140.dll', 'msvcp140_1.dll', 'vcruntime140.dll', 'vcruntime140_1.dll'];

test('locked CRT supports compatible toolsets and rejects newer MSVC builds', () => {
  const runtime = windowsRuntimeIdentity();
  assert.deepEqual(
    runtime.files.map((file) => file.name),
    dlls,
  );
  checkRuntimeCompatibility(runtime, '14.44.35207');
  checkRuntimeCompatibility(runtime, '14.44.35211');
  assert.throws(() => checkRuntimeCompatibility(runtime, '14.44.35212'), /VCREDIST/);
  assert.throws(() => checkRuntimeCompatibility(runtime, '14.50.10000'), /VCREDIST/);
});

test('Windows verifies the archive, DLLs, manifest and both installed directories', async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'ossia-redist-'));
  const download = vi.spyOn(globalThis, 'fetch');
  try {
    const engine = path.join(root, 'vendor');
    const crt = path.join(root, 'crt');
    const stage = path.join(root, 'stage');
    const lock = {
      target: 'mingw-x86_64',
      engineBuildId: 'fixture',
      archive: { sha256: 'digest' },
      requiredDirectories: [],
      tools: {},
    };
    fs.mkdirSync(path.join(engine, 'bin'), { recursive: true });
    fs.writeFileSync(path.join(engine, 'bin/python.exe'), 'python');
    writeInventory(engine, lock);
    fs.mkdirSync(crt, { recursive: true });
    for (const dll of dlls) fs.writeFileSync(path.join(crt, dll), dll);
    const archive = path.join(root, 'fixture.tar');
    execFileSync('tar', ['-cf', archive, '-C', root, 'crt']);
    const runtime = windowsRuntimeIdentity();
    runtime.archive.sha256 = sha256(archive);
    runtime.archive.directory = 'crt';
    for (const file of runtime.files) file.sha256 = sha256(path.join(crt, file.name));
    const options = { cache: root, tools: '14.44.35207', runtime };
    const prepare = () => stageWindowsRuntime(stage, engine, lock, options);
    download.mockResolvedValueOnce(new Response('corrupt'));
    await assert.rejects(prepare(), /archive checksum/);
    download.mockResolvedValueOnce(new Response(fs.readFileSync(archive)));
    const staged = await prepare();
    assert.equal(download.mock.calls[0][0], runtime.archive.url);
    const invalid = structuredClone(runtime);
    invalid.files[0].sha256 = '0'.repeat(64);
    await assert.rejects(
      stageWindowsRuntime(stage, engine, lock, { ...options, runtime: invalid }),
      /checksum mismatch: msvcp140.dll/,
    );
    assert.equal(download.mock.calls.length, 2);
    assert.ok(!fs.existsSync(path.join(engine, 'bin/vcruntime140.dll')));
    assert.deepEqual(fs.readdirSync(staged.crt).sort(), dlls);
    verifyTree(staged.engine, lock, false);
    const installed = path.join(root, 'installed');
    fs.cpSync(staged.crt, installed, { recursive: true });
    fs.cpSync(staged.engine, path.join(installed, 'engine'), { recursive: true });
    verifyWindowsRuntime(installed, runtime, runtime);
    assert.throws(() => verifyWindowsRuntime(installed, undefined, runtime), /manifest/);
    const changed = structuredClone(runtime);
    changed.files[0].fileVersion = '14.44.35211.2';
    assert.throws(() => verifyWindowsRuntime(installed, changed, runtime), /manifest/);
    fs.writeFileSync(path.join(installed, 'engine/bin/vcruntime140.dll'), 'stale');
    assert.throws(() => verifyWindowsRuntime(installed, runtime, runtime), /vcruntime140.dll/);
    fs.unlinkSync(path.join(installed, 'msvcp140.dll'));
    assert.throws(() => verifyWindowsRuntime(installed, runtime, runtime), /msvcp140.dll/);
  } finally {
    download.mockRestore();
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test('reject startup DirectML imports even if the build machine supplies the DLL', () => {
  const normal = '  Image has the following dependencies:\r\n\r\n    KERNEL32.dll\r\n';
  const delay = '  Image has the following delay load dependencies:\r\n\r\n    DirectML.dll\r\n';
  assert.throws(() => checkDependencies(normal + '    DIRECTML.dll\r\n' + delay), /DirectML/);
  assert.throws(() => checkDependencies(''), /dependencies/);
  checkDependencies(normal + delay);
  checkDependencies(normal);
});

test('only the installed app can depend on app-local VC++ DLLs', () => {
  const normal = '  Image has the following dependencies:\r\n\r\n    KERNEL32.dll\r\n';
  checkDependencies(normal, { launcher: true });
  for (const name of ['MSVCP140.dll', 'msvcp140_1.dll', 'VCRUNTIME140_1.dll']) {
    const imports = normal + `    ${name}\r\n`;
    checkDependencies(imports);
    assert.throws(() => checkDependencies(imports, { launcher: true }), /VC\+\+/);
  }
});
