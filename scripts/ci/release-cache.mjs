// Only used by the single-slot native workers after verifying protected main.
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';

import { fileIdentity, main as generate, sha256 } from '../docs/generate.mjs';

const windows = process.platform === 'win32';
const triples = windows
  ? ['x86_64-pc-windows-msvc']
  : ['aarch64-apple-darwin', 'x86_64-apple-darwin'];
const cargoDirs = ['.fingerprint', 'build', 'deps'];
const read = (file) => fs.readFileSync(file, 'utf8').trim();
const hash = (values) => createHash('sha256').update(JSON.stringify(values)).digest('hex');
const command = (file, ...args) => execFileSync(file, args, { encoding: 'utf8' }).trim();
const remove = (dir) => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 3 });

function toolchain() {
  if (!windows)
    return [
      command('xcrun', 'clang', '--version'),
      command('xcrun', '--show-sdk-path'),
      command('xcrun', '--show-sdk-version'),
    ];
  const programs = process.env['ProgramFiles(x86)'];
  const vs = command(
    path.join(programs, 'Microsoft Visual Studio/Installer/vswhere.exe'),
    '-latest',
    '-products',
    '*',
    '-requires',
    'Microsoft.VisualStudio.Component.VC.Tools.x86.x64',
    '-property',
    'installationPath',
  );
  if (!vs) throw new Error('MSVC not found');
  return [
    vs,
    read(path.join(vs, 'VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt')),
    fs.readdirSync(path.join(programs, 'Windows Kits/10/Include')).sort(),
  ];
}

function rustKey() {
  const flags = Object.keys(process.env)
    .filter((name) =>
      /^(CARGO_PROFILE_RELEASE|CARGO_TARGET_.*_RUSTFLAGS|RUSTFLAGS|CARGO_ENCODED_RUSTFLAGS|MACOSX_DEPLOYMENT_TARGET|SDKROOT|CC$|CXX$|CFLAGS|CXXFLAGS)/.test(
        name,
      ),
    )
    .sort()
    .map((name) => [name, process.env[name]]);
  return hash([
    1,
    triples,
    command('rustc', '-Vv'),
    command('cargo', '-V'),
    toolchain(),
    flags,
    ...[
      'Cargo.lock',
      'Cargo.toml',
      'packages/desktop/src-tauri/Cargo.toml',
      'scripts/package/package.mjs',
    ].map(sha256),
  ]);
}

export function validDocs(directory, lock, digest) {
  try {
    const file = path.join(directory, 'manifest.json');
    if (sha256(file) !== digest) return false;
    const manifest = JSON.parse(read(file));
    const identity = fileIdentity(directory);
    return (
      manifest.version === lock.version &&
      manifest.formatVersion === lock.formatVersion &&
      manifest.archiveSha256 === lock.sha256 &&
      manifest.contentHash === identity.contentHash &&
      isDeepStrictEqual(manifest.files, identity.files)
    );
  } catch (error) {
    if (error.code === 'ENOENT' || error instanceof SyntaxError) return false;
    throw error;
  }
}

async function documentation(root, action) {
  const lock = JSON.parse(read('vendor/DOCS.lock'));
  const key = hash([
    process.versions.node,
    process.versions.sqlite,
    process.versions.icu,
    ...['vendor/DOCS.lock', 'scripts/docs/generate.mjs', 'pnpm-lock.yaml'].map(sha256),
  ]);
  const slot = path.join(root, 'docs');
  const pack = path.join(slot, 'pack');
  const marker = path.join(slot, key);
  const output = path.join('vendor/docs/lilypond', lock.version);
  if (action === 'save') {
    if (!fs.existsSync(marker)) {
      remove(slot);
      fs.cpSync(output, pack, { recursive: true });
      fs.writeFileSync(marker, sha256(path.join(output, 'manifest.json')));
    }
    return;
  }
  if (fs.existsSync(output)) throw new Error('Expected a fresh documentation directory');
  if (fs.existsSync(marker) && validDocs(pack, lock, read(marker))) {
    fs.cpSync(pack, output, { recursive: true });
    console.log(
      'Documentation cache hit',
      JSON.parse(read(path.join(output, 'manifest.json'))).contentHash,
    );
    return;
  }
  console.log('Documentation cache miss');
  fs.rmSync(marker, { force: true });
  await generate(['--download', '--refresh']);
}

// Only Cargo dependency directories cross jobs. Discard workspace fingerprints,
// build-script output and libraries so version stamps and local sources rebuild.
export function promote(target, slot, key, architectures) {
  const stage = slot + '.incoming';
  remove(stage);
  for (const arch of ['', ...architectures]) {
    const relative = path.join(arch, 'release');
    const dest = path.join(stage, 'target', relative);
    fs.mkdirSync(dest, { recursive: true });
    for (const name of cargoDirs) {
      const dir = path.join(dest, name);
      fs.renameSync(path.join(target, relative, name), dir);
      for (const entry of fs.readdirSync(dir)) {
        if (/^(lib)?ossia[-_.]/i.test(entry)) remove(path.join(dir, entry));
      }
    }
  }
  fs.writeFileSync(path.join(stage, 'key'), key);
  remove(slot);
  fs.renameSync(stage, slot);
}

function copyTarget(source) {
  if (!windows) {
    execFileSync('cp', ['-cRp', source, 'target']);
    return;
  }
  // Preserve Cargo timestamps. A fresh destination must report only new files.
  const result = spawnSync(
    'robocopy',
    [source, 'target', '/E', '/COPY:DAT', '/MT:8', '/R:1', '/W:1', '/NFL', '/NDL'],
    { stdio: 'inherit' },
  );
  if (result.error) throw result.error;
  if (result.status !== 1) throw new Error('Incomplete Release snapshot copy');
}

async function main(action, root) {
  if (!root || !path.isAbsolute(root)) throw new Error('Expected a native cache directory');
  fs.mkdirSync(root, { recursive: true });
  const slot = path.join(root, 'rust');
  const marker = path.join(slot, 'key');
  const key = rustKey();
  const hit =
    fs.existsSync(marker) &&
    read(marker) === key &&
    ['', ...triples].every((arch) =>
      cargoDirs.every((name) =>
        fs
          .lstatSync(path.join(slot, 'target', arch, 'release', name), { throwIfNoEntry: false })
          ?.isDirectory(),
      ),
    );
  if (action === 'save') {
    await documentation(root, action);
    if (!hit) {
      console.time('Save Release dependencies');
      promote('target', slot, key, triples);
      console.timeEnd('Save Release dependencies');
    }
    return;
  }
  if (
    action !== 'prepare' ||
    fs.existsSync('target') ||
    fs.existsSync('artifacts') ||
    process.env.CARGO_TARGET_DIR
  )
    throw new Error('Expected a fresh Release checkout');
  remove(slot + '.incoming');
  console.time('Offline documentation');
  await documentation(root, action);
  console.timeEnd('Offline documentation');
  console.log('Release dependency cache', hit ? 'hit' : 'miss', key);
  if (hit) {
    console.time('Restore Release dependencies');
    copyTarget(path.join(slot, 'target'));
    console.timeEnd('Restore Release dependencies');
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url))
  await main(...process.argv.slice(2));
