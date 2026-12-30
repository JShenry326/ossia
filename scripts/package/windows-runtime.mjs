import { execFileSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';

import { sha256, writeInventory } from '../engine/engine.mjs';
import { visualStudioPath } from './windows-tools.mjs';

// msvcp140.dll itself imports both vcruntime DLLs.
export const windowsRuntimeFiles = [
  'msvcp140.dll',
  'msvcp140_1.dll',
  'vcruntime140.dll',
  'vcruntime140_1.dll',
];

const vendor = fileURLToPath(new URL('../../vendor/', import.meta.url));

/** Use the same CRT lock for the package, source manifest and release cache. */
export function windowsRuntimeIdentity() {
  const runtime = JSON.parse(fs.readFileSync(path.join(vendor, 'VCREDIST.lock'), 'utf8'));
  if (
    runtime.architecture !== 'x64' ||
    !isDeepStrictEqual(
      runtime.files.map((file) => file.name),
      windowsRuntimeFiles,
    ) ||
    !/^[a-f0-9]{64}$/.test(runtime.archive.sha256) ||
    !runtime.archive.directory.endsWith('/' + runtime.redistVersion + '/x64/Microsoft.VC143.CRT') ||
    runtime.files.some(
      (file) =>
        !/^\d+\.\d+\.\d+\.\d+$/.test(file.fileVersion) || !/^[a-f0-9]{64}$/.test(file.sha256),
    )
  )
    throw new Error('Invalid vendor/VCREDIST.lock');
  return runtime;
}

/** A newer MSVC toolset needs a reviewed runtime upgrade before packaging. */
export function checkRuntimeCompatibility(runtime, tools) {
  if (
    !/^\d+\.\d+\.\d+$/.test(tools) ||
    runtime.files.some((file) => tools.localeCompare(file.fileVersion, 'en', { numeric: true }) > 0)
  )
    throw new Error(`Check vendor/VCREDIST.lock before packaging with MSVC ${tools}`);
}

async function runtimeArchive(archive, cache) {
  const file = path.join(cache, archive.sha256 + '.vsix');
  if (fs.existsSync(file) && sha256(file) === archive.sha256) return file;
  const response = await fetch(archive.url, { signal: AbortSignal.timeout(120000) });
  if (!response.ok) throw new Error(`VC++ runtime download: HTTP ${response.status}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  if (createHash('sha256').update(bytes).digest('hex') !== archive.sha256)
    throw new Error('VC++ runtime archive checksum mismatch');
  fs.mkdirSync(cache, { recursive: true });
  const temp = file + '.' + randomUUID() + '.tmp';
  try {
    fs.writeFileSync(temp, bytes);
    fs.renameSync(temp, file);
  } finally {
    fs.rmSync(temp, { force: true });
  }
  return file;
}

function toolsVersion(vs) {
  return fs
    .readFileSync(path.join(vs, 'VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt'), 'utf8')
    .trim();
}

/** Keep verified vendor files untouched. Python runs from engine/bin, with its own DLL search path. */
export async function stageWindowsRuntime(
  stage,
  source,
  lock,
  {
    runtime = windowsRuntimeIdentity(),
    tools = toolsVersion(visualStudioPath()),
    cache = path.join(vendor, 'dist'),
  } = {},
) {
  checkRuntimeCompatibility(runtime, tools);
  const archive = await runtimeArchive(runtime.archive, cache);
  const crt = path.join(stage, 'crt');
  const engine = path.join(stage, 'engine');
  fs.mkdirSync(crt, { recursive: true });
  // Windows ships bsdtar, which can read VSIX (ZIP) archives directly.
  const tar =
    process.platform === 'win32' ? path.join(process.env.SystemRoot, 'System32/tar.exe') : 'tar';
  for (const { name, sha256: digest } of runtime.files) {
    const bytes = execFileSync(tar, ['-xOf', archive, runtime.archive.directory + '/' + name], {
      maxBuffer: 8 << 20,
    });
    if (createHash('sha256').update(bytes).digest('hex') !== digest)
      throw new Error(`VC++ runtime checksum mismatch: ${name}`);
    fs.writeFileSync(path.join(crt, name), bytes);
  }
  fs.cpSync(source, engine, { recursive: true, preserveTimestamps: true });
  fs.copyFileSync(
    path.join(crt, 'vcruntime140.dll'),
    path.join(engine, 'bin/vcruntime140.dll'),
    fs.constants.COPYFILE_EXCL,
  );
  writeInventory(engine, lock);
  return { crt, engine };
}

/** Verify the recorded provenance against the lock and both installed copies. */
export function verifyWindowsRuntime(root, recorded, expected = windowsRuntimeIdentity()) {
  if (!isDeepStrictEqual(recorded, expected))
    throw new Error('Windows runtime manifest does not match vendor/VCREDIST.lock');
  for (const { name, sha256: digest } of expected.files) {
    if (sha256(path.join(root, name)) !== digest)
      throw new Error(`Incorrect Windows runtime: ${name}`);
    if (name === 'vcruntime140.dll' && sha256(path.join(root, 'engine/bin', name)) !== digest)
      throw new Error(`Incorrect Windows runtime: engine/bin/${name}`);
  }
}

/** DirectML is optional. Only the ordinary imports must work without it. */
export function checkDependencies(output, { launcher = false } = {}) {
  const normal = output
    .split('Image has the following dependencies:')[1]
    ?.split('Image has the following delay load dependencies:')[0];
  if (!normal || !/^\s*kernel32\.dll\s*$/im.test(normal))
    throw new Error('Cannot read Windows executable dependencies');
  if (/^\s*directml\.dll\s*$/im.test(normal))
    throw new Error('DirectML.dll must not be a startup dependency');
  if (launcher && /^\s*(?:msvcp|vcruntime|concrt|vcomp)\d+[^\s]*\.dll\s*$/im.test(output))
    throw new Error('Windows CLI launcher must run without the VC++ redistributable');
}

/** Check the installed executable even on machines that already have DirectML. */
export function verifyWindowsImports(executable, options) {
  const vs = visualStudioPath();
  const dumpbin = path.join(vs, 'VC/Tools/MSVC', toolsVersion(vs), 'bin/Hostx64/x64/dumpbin.exe');
  checkDependencies(
    execFileSync(dumpbin, ['/nologo', '/dependents', executable], {
      encoding: 'utf8',
      env: { ...process.env, VSLANG: '1033' },
    }),
    options,
  );
}
