import { execFileSync } from 'node:child_process';
import { verify } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

import { cosClient, objectKey, putObject } from '../release/cos.mjs';
import { OSSIA_SOURCE } from '../release/download-source.mjs';
import { compile, signed, digest, png } from './manifest.mjs';

const root = 'website/dist/community';
const env = process.env;
const config = JSON.parse(readFileSync('community/community.json'));
const payload = compile(config);
const files = [...new Set(config.channels.flatMap((ch) => (ch.image ? [ch.image] : [])))];
const name = 'community.json';

const publicKey = readFileSync('community/public.pem');

function git(...args) {
  return execFileSync('git', args, { encoding: 'utf8' }).trim();
}

function checkHead() {
  if (!env.GITHUB_ACTIONS) return;
  git('fetch', '--no-tags', 'origin', 'main');
  for (const path of ['community', 'scripts/community', '.github/workflows/pages.yml']) {
    if (git('rev-parse', 'FETCH_HEAD:' + path) !== git('rev-parse', 'HEAD:' + path))
      throw new Error('Superseded publication');
  }
}

// Include images needed by cached directories until expiry or explicit removal.
function retainedImages() {
  const paths = new Set(files);
  if (!env.GITHUB_ACTIONS && !existsSync('.git')) return paths;
  const path = 'community/community.json';
  // Draft revisions before the publisher existed were never release candidates.
  const [beforePublisher] = git(
    'log',
    '--first-parent',
    '--reverse',
    '--diff-filter=A',
    '--format=%P',
    '--',
    'scripts/community/publish.mjs',
  ).split(/\s/);
  const commits = git(
    'log',
    '--first-parent',
    '--diff-filter=AM',
    '--format=%H',
    beforePublisher ? beforePublisher + '..HEAD' : 'HEAD',
    '--',
    path,
  ).split('\n');
  for (const commit of commits.filter(Boolean)) {
    const bytes = git('show', commit + ':' + path);
    let previous;
    try {
      previous = JSON.parse(bytes);
    } catch {
      // A malformed intermediate commit could never have been published.
      continue;
    }
    if (!Number.isSafeInteger(previous?.revision)) continue;
    if (
      previous.revision > config.revision ||
      (previous.revision === config.revision && JSON.stringify(previous) !== JSON.stringify(config))
    ) {
      throw new Error('Increase the community revision beyond ' + previous.revision);
    }
    if (!Array.isArray(previous.channels)) continue;
    for (const channel of previous.channels) {
      if (
        channel?.type !== 'qrcode' ||
        typeof channel.image !== 'string' ||
        !/^images\/[a-f0-9]{64}\.png$/.test(channel.image)
      )
        continue;
      if (channel.expiresAt !== undefined && !(Date.parse(channel.expiresAt) > Date.now()))
        continue;
      if (existsSync(join('community', channel.image))) paths.add(channel.image);
    }
  }
  return paths;
}

function onMainHistory(sha) {
  return (
    /^[a-f0-9]{40}$/.test(sha) &&
    git('rev-list', '--first-parent', 'HEAD').split('\n').includes(sha)
  );
}

function checkPagesArtifact() {
  if (env.PAGES_SHA !== git('rev-parse', 'HEAD')) throw new Error('Unexpected Pages deployment');
  for (const path of [...files, name]) {
    const expected =
      path === name ? env.COMMUNITY_SHA : digest(readFileSync(join('community', path)));
    if (digest(readFileSync(join(root, path))) !== expected)
      throw new Error('Unexpected Pages artifact: ' + path);
  }
}

function verifyPublished(envelope, origin) {
  const bytes = Buffer.from(envelope.payload, 'base64');
  if (!verify(null, bytes, publicKey, Buffer.from(envelope.signature, 'base64')))
    throw new Error('Invalid community signature at ' + origin);
  const { revision } = JSON.parse(bytes.toString('utf8'));
  if (
    !Number.isSafeInteger(revision) ||
    revision < 1 ||
    revision > config.revision ||
    (revision === config.revision && !bytes.equals(Buffer.from(payload)))
  )
    throw new Error('Conflicting community revision ' + revision + ' at ' + origin);
}

async function probe(path) {
  const url = OSSIA_SOURCE + '/community/' + path;
  const expected = digest(readFileSync(join(root, path)));
  for (let attempt = 0; attempt < 8; attempt++) {
    try {
      const response = await fetch(url, {
        cache: 'no-store',
        redirect: 'error',
        signal: AbortSignal.timeout(15000),
      });
      if (!response.ok) throw new Error(url + ' HTTP ' + response.status);
      if (digest(Buffer.from(await response.arrayBuffer())) !== expected)
        throw new Error('Unexpected content at ' + url);
      console.log('Verified', url);
      return;
    } catch (error) {
      if (attempt === 7) throw error;
      await delay(5000);
    }
  }
}

async function mirror() {
  checkHead();
  checkPagesArtifact();
  for (const key of ['BUCKET', 'REGION', 'SECRET_ID', 'SECRET_KEY'])
    if (!env['OSSIA_RELEASES_' + key]) throw new Error('Missing COS configuration: ' + key);
  const client = cosClient({
    secretId: env.OSSIA_RELEASES_SECRET_ID,
    secretKey: env.OSSIA_RELEASES_SECRET_KEY,
    securityToken: env.OSSIA_RELEASES_SECURITY_TOKEN,
  });
  const bucket = env.OSSIA_RELEASES_BUCKET;
  const region = env.OSSIA_RELEASES_REGION;
  const key = (path) => objectKey(env.OSSIA_RELEASES_PREFIX, 'community', path);
  const read = async (path) => {
    const response = await client.getObject({ Bucket: bucket, Region: region, Key: key(path) });
    return response.Body;
  };
  for (const path of [...files, name]) {
    if (path === name) {
      checkHead();
      // Only a missing object permits first publication. A missing bucket or
      // denied read must never be interpreted as an empty directory.
      const previous = await read(name).catch((error) => {
        if (
          error.statusCode === 404 &&
          (error.code === 'NoSuchKey' || error.error?.Code === 'NoSuchKey')
        )
          return null;
        throw error;
      });
      if (previous !== null) verifyPublished(JSON.parse(String(previous)), 'COS');
    }
    const body = readFileSync(join(root, path));
    await putObject({
      client,
      bucket,
      region,
      acl: env.OSSIA_RELEASES_ACL,
      key: key(path),
      body,
      contentType: path === name ? 'application/json' : 'image/png',
      cacheControl: path === name ? 'no-cache' : 'public,max-age=31536000,immutable',
    });
    if (digest(await read(path)) !== digest(body))
      throw new Error('Unexpected COS object: ' + path);
    console.log('Verified COS object', path);
  }
}

switch (process.argv[2]) {
  case 'plan': {
    const sha = env.MIRROR_SHA;
    // Image paths contain their content hashes. Only the manifest, compiler
    // and signing key affect the signed directory.
    const changed =
      env.FORCE_SYNC === 'true' ||
      !onMainHistory(sha) ||
      git(
        'diff',
        '--name-only',
        sha,
        'HEAD',
        '--',
        'community/community.json',
        'community/public.pem',
        'scripts/community/manifest.mjs',
      ) !== '';
    console.log(changed);
    break;
  }
  case 'probe':
    for (const path of [...files, name]) await probe(path);
    break;
  case 'build': {
    const paths = retainedImages();
    if (env.GITHUB_ACTIONS) {
      checkHead();
      if (env.PAGES_SHA !== 'initial' && !onMainHistory(env.PAGES_SHA))
        throw new Error('Unexpected Pages deployment: ' + env.PAGES_SHA);
    }
    const envelope = signed(payload, env.OSSIA_COMMUNITY_SIGNING_KEY, publicKey);
    mkdirSync(join(root, 'images'), { recursive: true });
    for (const path of paths) {
      const bytes = readFileSync(join('community', path));
      if (png(bytes) !== path) throw new Error('Invalid image: ' + path);
      writeFileSync(join(root, path), bytes);
    }
    writeFileSync(join(root, name), envelope);
    break;
  }
  case 'mirror':
    await mirror();
    break;
  default:
    throw new Error('Expected plan, build, mirror or probe');
}
