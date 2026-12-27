import { readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

import react from '@vitejs/plugin-react';
import { parse, serialize } from 'parse5';

import { guides } from './guides/catalog.mjs';
import { openingViewport, replayContent } from './guides/replay.mjs';
import { scorePages } from './scores/pages.mjs';

const root = fileURLToPath(new URL('.', import.meta.url));

function setupSkill() {
  const source = fileURLToPath(new URL('../skills/ossia-setup/SKILL.md', import.meta.url));
  return {
    name: 'ossia-setup-skill',
    configureServer(server) {
      server.middlewares.use((request, response, next) => {
        if (
          !['GET', 'HEAD'].includes(request.method) ||
          request.url.split('?')[0] !== '/SETUP.md'
        ) {
          return next();
        }
        response.setHeader('Content-Type', 'text/markdown; charset=utf-8');
        response.end(readFileSync(source));
      });
    },
    generateBundle() {
      this.addWatchFile(source);
      this.emitFile({ type: 'asset', fileName: 'SETUP.md', source: readFileSync(source) });
    },
  };
}

const pages = [
  'index.html',
  'cases/index.html',
  'scores/index.html',
  'download/index.html',
  'faq/index.html',
  ...Object.keys(guides).map((path) => path.slice(1) + 'index.html'),
  'scores/_viewer/index.html',
];

const entries = pages.flatMap((page) => [page, 'zh/' + page]);
// Chinese pages and individual guides share templates with their English entries.
const templates = new Map();
for (const file of entries) {
  const source = file.replace(/^zh\//, '');
  const template =
    source.startsWith('cases/') && source !== 'cases/index.html' ? 'guides/index.html' : source;
  if (template !== file) templates.set(file, join(root, template));
}

// Static hosting has no redirect rules. Keep bookmarks without indexing duplicate articles.
const legacyGuides = new Map();
for (const prefix of ['', '/zh']) {
  for (const path of ['/cases/', ...Object.keys(guides)]) {
    legacyGuides.set(prefix + path.replace('/cases/', '/guides/'), prefix + path);
  }
}

function websiteHtml() {
  return {
    name: 'ossia-website-html',
    resolveId(id) {
      if (templates.has(relative(root, id).replaceAll('\\', '/'))) return id;
    },
    load(id) {
      const template = templates.get(relative(root, id).replaceAll('\\', '/'));
      if (template) return readFileSync(template, 'utf8');
    },
    configureServer(server) {
      const directories = new Set(
        entries.map((file) => '/' + file.slice(0, -'/index.html'.length)),
      );
      server.middlewares.use(async (request, response, next) => {
        if (!['GET', 'HEAD'].includes(request.method)) return next();
        const path = request.url.split('?')[0];
        const legacy = legacyGuides.get(path.endsWith('/') ? path : path + '/');
        if (legacy) {
          response.writeHead(308, { Location: legacy + request.url.slice(path.length) });
          response.end();
          return;
        }
        if (path !== '/' && directories.has(path)) {
          response.writeHead(308, { Location: path + '/' + request.url.slice(path.length) });
          response.end();
          return;
        }
        const file = path.slice(1).replace(/\/$/, '/index.html');
        const template = templates.get(file);
        if (!template) return next();
        try {
          const html = await server.transformIndexHtml('/' + file, readFileSync(template, 'utf8'));
          response.setHeader('Content-Type', 'text/html; charset=utf-8');
          response.end(html);
        } catch (error) {
          next(error);
        }
      });
    },
    transformIndexHtml: {
      order: 'pre',
      handler(html, { filename }) {
        if (!html.includes('<!-- header -->')) return html;
        const entry = relative(root, filename).replaceAll('\\', '/');
        const file = entry.replace(/^zh\//, '');
        const page = file === 'index.html' ? 'intro' : file.split('/')[0];
        const prefix = '../'.repeat(file.split('/').length - 1) || './';
        if (file === 'cases/index.html') {
          html = html.replace(/{{(score|viewport):([a-z0-9-]+)}}/g, (_, type, slug) => {
            const { score } = guides['/cases/' + slug + '/'];
            return type === 'viewport'
              ? openingViewport(score)
              : '/scores/' + score + '/preview.svg';
          });
        } else if (page === 'cases') {
          const path = '/' + file.slice(0, -'index.html'.length);
          html = html
            .replaceAll('{{root}}', prefix)
            .replace('<!-- guide-content -->', () =>
              replayContent(guides[path], entry.startsWith('zh/') ? 'zh' : 'en'),
            );
        }
        return html
          .replace('<html lang="en">', '<html lang="en" data-page="' + page + '">')
          .replace(/<!-- (header|footer|setup|guide|download-cta) -->/g, (_, name) => {
            const path = name === 'guide' ? 'download/guide.html' : 'partials/' + name + '.html';
            const content = readFileSync(join(root, path), 'utf8').replaceAll('{{root}}', prefix);
            if (name !== 'header') return content;
            return content.replace('data-nav="' + page + '"', 'aria-current="page"');
          });
      },
    },
    enforce: 'post',
    generateBundle(_, bundle) {
      for (const [path, target] of legacyGuides) {
        const lang = path.startsWith('/zh/') ? 'zh' : 'en';
        const name = lang === 'zh' ? '查看案例' : 'View examples';
        this.emitFile({
          type: 'asset',
          fileName: path.slice(1) + 'index.html',
          source: `<!doctype html><html lang="${lang}"><meta charset="utf-8"><title>${name}</title>
            <meta name="robots" content="noindex"><link rel="canonical" href="https://ossia.apporz.com${target}">
            <script>location.replace('${target}' + location.search + location.hash)</script>
            <noscript><meta http-equiv="refresh" content="0;url=${target}"></noscript>
            <a href="${target}">${name}</a></html>`,
        });
      }
      function findImage(node) {
        if (node.tagName === 'img') return node;
        for (const child of node.childNodes ?? []) {
          const image = findImage(child);
          if (image) return image;
        }
      }
      function visit(node, filename) {
        // Vite does not rebase generated files outside the public directory.
        if (node.tagName === 'img') {
          const src = node.attrs.find((attr) => attr.name === 'src');
          if (src?.value.startsWith('/scores/') && src.value.includes('/preview.svg')) {
            src.value = '../'.repeat(filename.split('/').length - 1) + src.value.slice(1);
          }
        }
        // Social previews need the public URL of the final hashed image.
        if (node.tagName === 'meta' && node.attrs.some((attr) => attr.value === 'og:image')) {
          const image = node.attrs.find((attr) => attr.name === 'content');
          image.value = new URL(image.value, 'https://ossia.apporz.com/' + filename).href;
        }
        if (node.tagName === 'a' && node.attrs.some((attr) => attr.name === 'data-lightbox')) {
          const image = findImage(node);
          const src = image?.attrs.find((attr) => attr.name === 'src')?.value;
          const href = node.attrs.find((attr) => attr.name === 'href');
          if (!src || !href) throw new Error('Lightbox link must contain an image and href');
          href.value = src;
        }
        for (const child of node.childNodes ?? []) visit(child, filename);
      }
      for (const filename of entries) {
        const page = bundle[filename];
        if (!page || page.type !== 'asset') throw new Error('Missing built website ' + filename);
        const document = parse(String(page.source));
        visit(document, filename);
        page.source = serialize(document);
      }
    },
  };
}

export default {
  root,
  appType: 'mpa',
  base: './',
  plugins: [react(), websiteHtml(), scorePages(), setupSkill()],
  build: {
    assetsInlineLimit: 0,
    rolldownOptions: {
      input: entries.map((page) => join(root, page)),
      output: {
        codeSplitting: {
          groups: [
            { name: 'react', test: /[\\/]node_modules[\\/](?:react|react-dom|scheduler)[\\/]/ },
          ],
        },
        assetFileNames: 'assets/[name]-[hash:16][extname]',
        chunkFileNames: 'assets/[name]-[hash:16].js',
        entryFileNames: 'assets/[name]-[hash:16].js',
      },
    },
  },
};
