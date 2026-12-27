import { guitar, transpose } from './arrangements.mjs';
import { bach, duet, harmony } from './bach.mjs';
import { melody, piano } from './creation.mjs';
import image from './image.mjs';
import jianpu from './jianpu.mjs';
import pdf from './pdf.mjs';

/** Keep the case articles, static entries and sitemap in the same order. */
export const guides = Object.fromEntries(
  [pdf, bach, image, duet, guitar, jianpu, melody, piano, transpose, harmony].map((guide) => [
    '/cases/' + guide.slug + '/',
    guide,
  ]),
);
