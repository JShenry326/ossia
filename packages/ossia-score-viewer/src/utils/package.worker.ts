import { zipSync } from 'fflate';

import {
  packageLimits,
  type DrawingStroke,
  type SelectionAnnotation,
} from '../generated/protocol.ts';
import { unpackPublicPackage } from './publicPackage.ts';

export interface PackageRequest {
  url: string;
  sourceHash: string;
  annotations?: SelectionAnnotation[];
  strokes?: DrawingStroke[];
}

const utf8 = new TextEncoder();

function record(value: unknown) {
  const bytes = utf8.encode(JSON.stringify(value));
  if (bytes.length > packageLimits.record) throw new Error('Oversized package record');
  return bytes;
}

/** Extend only the verified public package. Never copy the full browser snapshot. */
async function personalize({ url, sourceHash, annotations, strokes }: PackageRequest) {
  const response = await fetch(url);
  if (!response.ok || Number(response.headers.get('content-length')) > packageLimits.websiteArchive)
    throw new Error('Invalid package response');
  const bytes = await response.arrayBuffer();
  if (bytes.byteLength > packageLimits.websiteArchive) throw new Error('Oversized package');
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
  const hash = Array.from(digest, (byte) => byte.toString(16).padStart(2, '0')).join('');
  if (hash !== new URL(url).searchParams.get('v')) throw new Error('Publication changed');
  const files = unpackPublicPackage(new Uint8Array(bytes));
  const manifest = JSON.parse(new TextDecoder().decode(files['manifest.json']));
  if (manifest.version !== 2 || manifest.sourceHash !== sourceHash)
    throw new Error('Wrong score revision');
  if (annotations) {
    if (
      annotations.length > packageLimits.annotations ||
      annotations.some(
        (note) =>
          note.targets.length > packageLimits.targets ||
          utf8.encode(note.text).length > packageLimits.text,
      )
    )
      throw new Error('Oversized annotations');
    manifest.annotations = true;
    files['annotations.json'] = record({ annotations });
  }
  if (strokes) {
    if (
      strokes.length > packageLimits.strokes ||
      strokes.some(
        (stroke) =>
          stroke.page < 1 ||
          stroke.width <= 0 ||
          stroke.width > 1 ||
          !stroke.points.length ||
          stroke.points.length > packageLimits.points ||
          stroke.points.some(({ x, y }) => x < 0 || x > 1 || y < 0 || y > 1),
      )
    )
      throw new Error('Invalid drawing');
    manifest.drawing = true;
    files['drawing.json'] = record(strokes);
  }
  files['manifest.json'] = record(manifest);
  return new Blob([zipSync(files, { level: 6, mtime: new Date(1980, 0, 1) })], {
    type: 'application/octet-stream',
  });
}

self.onmessage = ({ data }: MessageEvent<PackageRequest>) => {
  void personalize(data).then(
    (blob) => self.postMessage(blob),
    () => self.postMessage(null),
  );
};
