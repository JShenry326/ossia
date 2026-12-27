import audio from './audio.mjs';
import image from './image.mjs';
import jianpu from './jianpu.mjs';
import pdf from './pdf.mjs';

/** Keep the case articles, static entries and sitemap in the same order. */
export const guides = Object.fromEntries(
  [pdf, audio, image, jianpu].map((guide) => ['/cases/' + guide.slug + '/', guide]),
);
