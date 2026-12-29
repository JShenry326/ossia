import { readFileSync, statSync } from 'node:fs';
import { extname, join, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

import { audioFiles, readScores, scoreCategories } from '../../scripts/website/scores.mjs';
import { discoveryFiles, escapeHtml, localize, singlePage } from '../seo.mjs';
import { scorePreview } from './preview.mjs';

const template = 'scores/_viewer/index.html';

function bilingual(text) {
  return `<span lang="en">${escapeHtml(text.en)}</span><span lang="zh">${escapeHtml(text.zh)}</span>`;
}

function categoryFilters(scores) {
  const options = Object.entries({ '': { zh: '全部', en: 'All' }, ...scoreCategories });
  return options
    .map(([value, label]) => {
      if (value && !scores.some((score) => score.categories?.includes(value))) return '';
      return `<label>
      <input type="radio" name="category" value="${value}" ${value ? '' : 'checked'} />
      ${bilingual(label)}
    </label>`;
    })
    .join('\n');
}

function scoreCard({ slug, categories = [], title, subtitle, source, author, revision, render }) {
  const credits = [source, author].filter(Boolean).map(bilingual).join('<br>');
  const pageCount = render.manifest.pages.length;
  const pages = bilingual({
    en: pageCount === 1 ? '1 page' : `${pageCount} pages`,
    zh: `${pageCount} 页`,
  });
  return `<a class="score" data-categories="${categories.join(' ')}" href="./${slug}/" target="_blank" rel="noopener">
    <div class="preview">
      <img loading="lazy" src="/scores/${slug}/preview.svg?v=${encodeURIComponent(revision)}" alt="" />
    </div>
    <div class="score-body">
      <div class="score-meta">
        ${subtitle ? `<p class="subtitle">${bilingual(subtitle)}</p>` : ''}
        <p class="score-pages">${pages}</p>
      </div>
      <h2>${bilingual(title)}</h2>
      ${credits ? `<p class="score-credits">${credits}</p>` : ''}
    </div>
  </a>`;
}

/** Emit one real HTML entry per score, so shared links need no SPA rewrite. */
export function scorePages() {
  let root;
  let snapshot;
  let serving = false;
  function collection() {
    // A directory can be published before the dev watcher finishes its initial scan.
    const modified = serving ? statSync(root, { bigint: true }).mtimeNs : undefined;
    if (!snapshot || snapshot.modified !== modified) {
      const scores = readScores(root);
      const assets = audioFiles(scores);
      for (const { slug } of scores) {
        const page = readFileSync(join(root, slug, 'pages/1.svg'), 'utf8');
        assets.set('scores/' + slug + '/preview.svg', scorePreview(page));
      }
      const routes = new Map(scores.map((score) => [`/scores/${score.slug}/`, score]));
      const catalog = scores.filter((score) => score.listed !== false);
      snapshot = { scores, catalog, assets, routes, modified };
    }
    return snapshot;
  }

  const types = {
    '.svg': 'image/svg+xml',
    '.ogg': 'audio/ogg',
    '.mp3': 'audio/mpeg',
    '.json': 'application/json',
  };
  const viewer = fileURLToPath(new URL('./_viewer/index.html', import.meta.url));
  return {
    name: 'ossia-score-pages',
    enforce: 'post',
    configResolved(config) {
      root = join(config.publicDir, 'scores');
    },
    transformIndexHtml: {
      order: 'pre',
      handler(html, { path }) {
        const { catalog } = collection();
        const zh = path.startsWith('/zh/');
        const file = path.replace(/^\/(zh\/)?/, '').replace(/(^|\/)$/, '$1index.html');
        const filled = html
          .replace(
            '<!-- score-list -->',
            () =>
              '<script type="application/json" id="score-list">' +
              JSON.stringify(
                catalog.map(({ slug, title }) => ({ slug, title, href: '../' + slug + '/' })),
              ).replaceAll('<', '\\u003c') +
              '</script>',
          )
          .replace('<!-- categories -->', () => categoryFilters(catalog))
          .replace('<!-- scores -->', () => catalog.map(scoreCard).join('\n'));
        return localize(filled, file, zh ? 'zh' : 'en', catalog);
      },
    },
    configureServer(server) {
      serving = true;
      // A publish can replace a whole directory. Read the complete snapshot on
      // the next request, after the publisher finishes moving its files.
      server.watcher.add(root);
      server.watcher.on('all', (_, file) => {
        const path = resolve(file);
        if (path === root || path.startsWith(root + sep)) snapshot = undefined;
      });
      server.middlewares.use(async (request, response, next) => {
        if (!['GET', 'HEAD'].includes(request.method)) return next();
        const url = request.url.split('?')[0];
        const zh = url.startsWith('/zh/');
        const path = zh ? url.slice(3) : url;
        if (!path.startsWith('/scores/') && !path.startsWith('/audio/')) return next();
        try {
          const { routes, assets, scores } = collection();
          // Match a static host's directory redirects before resolving relative assets.
          if (routes.has(path + '/')) {
            response.writeHead(308, { Location: url + '/' + request.url.slice(url.length) });
            response.end();
            return;
          }
          const file = assets.get(path.slice(1));
          if (file) {
            response.setHeader('Content-Type', types[extname(path)] ?? 'text/plain');
            response.end(file);
            return;
          }
          const score = routes.get(path.replace(/index\.html$/, ''));
          if (!score) return next();
          const html = await server.transformIndexHtml(
            (zh ? '/zh/' : '/') + template,
            readFileSync(viewer, 'utf8'),
          );
          response.setHeader('Content-Type', 'text/html; charset=utf-8');
          response.end(singlePage(html, score, zh ? 'zh' : 'en', scores));
        } catch (error) {
          next(error);
        }
      });
    },
    generateBundle(_, bundle) {
      const { routes, assets, scores } = collection();
      for (const [fileName, source] of assets) {
        this.emitFile({ type: 'asset', fileName, source });
      }
      for (const [fileName, source] of Object.entries(discoveryFiles(scores))) {
        this.emitFile({ type: 'asset', fileName, source });
      }
      for (const lang of ['en', 'zh']) {
        const prefix = lang === 'zh' ? 'zh/' : '';
        const html = bundle[prefix + template].source;
        delete bundle[prefix + template];
        for (const [path, score] of routes) {
          this.emitFile({
            type: 'asset',
            fileName: prefix + path.slice(1) + 'index.html',
            source: singlePage(html, score, lang, scores),
          });
        }
      }
    },
  };
}
