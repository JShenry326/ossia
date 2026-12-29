import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { isDeepStrictEqual } from 'node:util';

import { packageLimits } from '../../packages/ossia-score-viewer/src/generated/protocol.ts';
import { unpackPublicPackage } from '../../packages/ossia-score-viewer/src/utils/publicPackage.ts';

const { source: maxSource, websiteArchive: maxPackage } = packageLimits;
const utf8 = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

/** Use the desktop encoder only when publishing, never during a normal website build. */
export function encodePackage(bytes, { zh, en }, instruments) {
  if (bytes.length > maxSource) throw new Error('Score source is too large');
  return execFileSync(
    'cargo',
    ['run', '--quiet', '-p', 'ossia-library', '--bin', 'website-package'],
    {
      cwd: new URL('../../', import.meta.url),
      input: JSON.stringify({ source: utf8.decode(bytes), zh, en, instruments }),
      maxBuffer: maxPackage,
    },
  );
}

/** Check the public file before serving it and return the contents for privacy checks. */
export function checkPackage(bytes, manifest, playback) {
  const info = manifest.import;
  if (
    bytes.length > maxPackage ||
    !isDeepStrictEqual(info, {
      package: 'score.ossia',
      sha256: createHash('sha256').update(bytes).digest('hex'),
      bytes: bytes.length,
    })
  )
    throw new Error('Invalid score package: ' + manifest.slug);
  const files = unpackPublicPackage(bytes);
  const metadata = utf8.decode(files['manifest.json']);
  const data = JSON.parse(metadata);
  const source = files['score.ly'];
  const { instruments } = data;
  const sourceHash = createHash('sha256').update(source).digest('hex');
  if (
    sourceHash !== manifest.render.manifest.sourceHash ||
    !isDeepStrictEqual(data, { version: 2, title: manifest.title, sourceHash, instruments }) ||
    !instruments ||
    typeof instruments !== 'object' ||
    Array.isArray(instruments) ||
    Object.entries(instruments).some(
      ([id, sound]) => !playback.parts.some((part) => part.id === id && part.instrument === sound),
    )
  )
    throw new Error('Source or instrument mismatch: ' + manifest.slug);
  const text = utf8.decode(source);
  if (!text.trim() || /\\include\b|[a-z]:\\|\0/i.test(text))
    throw new Error('Expected a self-contained LilyPond source');
  return [metadata, text];
}
