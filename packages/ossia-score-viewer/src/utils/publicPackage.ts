import { unzipSync } from 'fflate';

import { packageLimits } from '../generated/protocol.ts';

/** Both the publisher and the viewer accept only Rust's two-entry public subset. */
export function unpackPublicPackage(bytes: Uint8Array) {
  if (bytes.length > packageLimits.websiteArchive) throw new Error('Oversized score package');
  const expected = new Map<string, number>([
    ['manifest.json', packageLimits.websiteManifest],
    ['score.ly', packageLimits.source],
  ]);
  const files = unzipSync(bytes, {
    filter({ name, originalSize }) {
      const limit = expected.get(name);
      if (!limit || !originalSize || originalSize > limit)
        throw new Error('Unexpected or oversized file in score package: ' + name);
      expected.delete(name);
      return true;
    },
  });
  if (expected.size) throw new Error('Incomplete score package');
  return files;
}
