import { readFileSync } from 'node:fs';

import { parse, serialize } from 'parse5';

import { guides } from './guides/catalog.mjs';

const origin = 'https://ossia.apporz.com';
const pages = {
  '/': {
    en: [
      'Ossia – Free, Open-Source AI Music Notation Software',
      'Create, arrange and practice sheet music with your AI agent. Ossia is a local-first score editor for macOS and Windows with LilyPond engraving.',
    ],
    zh: [
      'Ossia - 免费开源的 AI 乐谱制作软件',
      '用自然语言与 AI Agent 一起创作、改编和练习乐谱。Ossia 本地优先，采用 LilyPond 排版，支持 macOS 和 Windows。',
    ],
  },
  '/cases/': {
    en: [
      'AI Sheet Music Examples – Transcription and Arrangement | Ossia',
      'Explore examples of transcribing audio, images and PDFs, arranging guitar tabs, converting to numbered notation and analyzing harmony in Ossia.',
    ],
    zh: [
      'AI 制谱案例 - 音频转谱、PDF 识谱与乐谱改编 | Ossia',
      '通过实际提示词和乐谱示例，了解如何用 Ossia 将音频、图片和 PDF 转成乐谱，改编吉他六线谱、转换简谱和分析和声。',
    ],
  },
  '/scores/': {
    en: [
      'Online Sheet Music – Read, Listen and Practice | Ossia',
      'Browse piano scores, guitar tabs and numbered notation. Play along in your browser, slow down or loop a passage without installing software.',
    ],
    zh: [
      '在线乐谱 - 钢琴谱、吉他六线谱与简谱 | Ossia',
      '在浏览器中查看和播放钢琴谱、吉他六线谱与简谱，调整速度、循环练习选段或跟随节拍器演奏，无需安装软件。',
    ],
  },
  '/faq/': {
    en: [
      'Ossia Help',
      'Learn how to install Ossia, connect AI agents, transcribe PDFs and audio, manage scores, practice, choose local models and protect your files.',
    ],
    zh: [
      '使用帮助 | Ossia',
      '了解如何安装和更新 Ossia、接入 AI Agent、识别 PDF 与音频、管理乐谱和循环练习，以及如何选择模型和保护文件隐私。',
    ],
  },
  ...Object.fromEntries(
    Object.entries(guides).map(([path, guide]) => [
      path,
      {
        zh: [guide.zh.title + ' | Ossia 案例', guide.zh.summary],
        en: [guide.en.title + ' | Ossia Examples', guide.en.summary],
      },
    ]),
  ),
  '/download/': {
    en: [
      'Download Ossia for macOS and Windows | Installation Guide',
      'Download the free Ossia score editor, follow the installation guide and connect an AI agent. Verify your connection.',
    ],
    zh: [
      '下载 Ossia - macOS 和 Windows 安装与配置指南',
      '免费下载 Ossia 乐谱制作软件，按指南完成 macOS 或 Windows 安装、接入 AI Agent 并验证连接。',
    ],
  },
};
const screenshots = {
  library: 'library-zh.webp',
  score: 'score-zh.webp',
  agent: 'screenshots/10-agent-connected.webp',
  updates: 'screenshots/13-update-settings.webp',
  export: 'screenshots/export-zh.webp',
  audio: 'screenshots/model-audio-zh.webp',
  omr: 'screenshots/model-score-zh.webp',
  practice: 'screenshots/practice-zh.webp',
};

/** Escape visible text and double-quoted attributes in generated HTML. */
export function escapeHtml(text) {
  return text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;');
}

function head(path, lang, title, description, data) {
  const url = origin + (lang === 'zh' ? '/zh' : '') + path;
  const name = escapeHtml(title);
  const summary = escapeHtml(description);
  return `<title>${name}</title>
    <meta name="description" content="${summary}">
    <link rel="canonical" href="${url}">
    <link rel="alternate" hreflang="en" href="${origin}${path}">
    <link rel="alternate" hreflang="zh-Hans" href="${origin}/zh${path}">
    <link rel="alternate" hreflang="x-default" href="${origin}${path}">
    <meta property="og:type" content="${guides[path] ? 'article' : 'website'}">
    <meta property="og:url" content="${url}">
    <meta property="og:title" content="${name}">
    <meta property="og:description" content="${summary}">
    <meta property="og:locale" content="${lang === 'zh' ? 'zh_CN' : 'en_US'}">
    <meta name="twitter:card" content="summary_large_image">
    <script type="application/ld+json">${JSON.stringify({ '@context': 'https://schema.org', ...data, url, name: data.name ?? title, description, inLanguage: lang }).replaceAll('<', '\\u003c')}</script>`;
}

function structuredData(path, lang, scores) {
  const prefix = origin + (lang === 'zh' ? '/zh' : '');
  const guide = guides[path];
  if (guide)
    return {
      '@type': 'TechArticle',
      headline: guide[lang].title,
      ...(guide.score && { mentions: { '@id': prefix + '/scores/' + guide.score + '/' } }),
      isPartOf: { '@type': 'CollectionPage', url: prefix + '/cases/' },
      about: { '@id': origin + '/#software' },
    };
  if (path === '/cases/')
    return {
      '@type': 'CollectionPage',
      hasPart: Object.entries(guides).map(([key, item]) => ({
        '@type': 'TechArticle',
        headline: item[lang].title,
        url: prefix + key,
      })),
    };
  if (path === '/')
    return {
      '@type': 'SoftwareApplication',
      name: 'Ossia',
      '@id': origin + '/#software',
      operatingSystem: 'macOS, Windows',
      applicationCategory: 'MultimediaApplication',
      isAccessibleForFree: true,
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
      sameAs: ['https://github.com/micooz/ossia'],
      downloadUrl: prefix + '/download/',
      isPartOf: { '@type': 'WebSite', name: 'Ossia', url: prefix + '/' },
    };
  if (path === '/scores/')
    return {
      '@type': 'ItemList',
      itemListElement: scores.map(({ slug, title }, i) => ({
        '@type': 'ListItem',
        position: i + 1,
        name: title[lang],
        url: prefix + '/scores/' + slug + '/',
      })),
    };
  return { '@type': 'WebPage' };
}

/** Localize the shared HTML before Vite resolves assets for each directory. */
export function localize(html, filename, lang, scores) {
  const zh = lang === 'zh';
  const path = '/' + filename.slice(0, -'index.html'.length);
  const messages = JSON.parse(
    readFileSync(new URL('./assets/translations.json', import.meta.url), 'utf8'),
  );
  if (pages[path]) {
    const [title, description] = pages[path][lang];
    const data = structuredData(path, lang, scores);
    if (path === '/faq/') {
      data['@type'] = 'FAQPage';
      data.mainEntity = Object.keys(messages)
        .filter((key) => key.startsWith('faq.') && key.endsWith('Question'))
        .map((key) => ({
          '@type': 'Question',
          name: messages[key][lang],
          acceptedAnswer: {
            '@type': 'Answer',
            text: messages[key.replace(/Question$/, 'Answer')][lang],
          },
        }));
    }
    html = html.replace('<!-- metadata -->', () => head(path, lang, title, description, data));
  }
  const document = parse(html);
  function visit(node) {
    const attr = (name) => node.attrs?.find((a) => a.name === name);
    const set = (name, value) => {
      const field = attr(name);
      if (field) field.value = value;
      else node.attrs.push({ name, value });
    };
    const text = (value) => {
      node.childNodes = [{ nodeName: '#text', value, parentNode: node }];
    };
    if (node.tagName === 'html' || node.tagName === 'main') set('lang', lang);
    if (attr('data-i18n')) text(messages[attr('data-i18n').value][lang]);
    for (const name of ['alt', 'aria-label']) {
      const key = attr('data-i18n-' + name);
      if (key) set(name, messages[key.value][lang]);
    }
    if (attr('class')?.value === 'language-trigger') {
      set('aria-label', zh ? '选择语言，简体中文' : 'Language, English');
      if (zh)
        node.childNodes.find((child) => child.tagName === 'span').childNodes[0].value = '简体中文';
    }
    if (attr('data-language')) set('aria-pressed', String(attr('data-language').value === lang));
    if (zh) {
      if (attr('data-locale-image'))
        set('src', '/assets/' + screenshots[attr('data-locale-image').value]);
      if (node.tagName === 'nav' && attr('id')?.value === 'site-navigation')
        set('aria-label', '主导航');
      if (node.tagName === 'dialog') set('aria-label', '查看大图');
      if (node.tagName === 'button' && node.parentNode.tagName === 'dialog')
        set('aria-label', '关闭大图');
      // Keep page-to-page links relative within /zh/, sharing all binary assets.
      for (const key of ['src', 'href', 'content']) {
        const value = attr(key)?.value;
        if (
          value?.startsWith('.') &&
          (key !== 'content' || attr('property')?.value === 'og:image') &&
          (node.tagName !== 'a' || attr('data-lightbox'))
        ) {
          set(key, new URL(value, origin + path).pathname);
        }
      }
    }
    if (node.childNodes)
      node.childNodes = node.childNodes.filter(
        (child) =>
          !(
            child.tagName === 'span' &&
            child.attrs.some((a) => a.name === 'lang' && a.value !== lang)
          ),
      );
    for (const child of node.childNodes ?? []) visit(child);
  }
  visit(document);
  return serialize(document);
}

// Only group verified editions of the same work. Titles alone are ambiguous.
const editions = [
  ['fur-elise', 'fur-elise-jianpu'],
  ['bach-bwv-846-jianpu', 'bach-bwv-846-harmony'],
  ['bach-bwv-208', 'bach-bwv-208-duet'],
];

const composers = new Map([
  ['Erik Satie', ['萨蒂', 'Satie']],
  ['Scott Joplin', ['乔普林', 'Joplin']],
  ['Fernando Sor', ['索尔', 'Sor']],
  ['Wolfgang Amadeus Mozart', ['莫扎特', 'Mozart']],
  ['Johann Sebastian Bach', ['巴赫', 'Bach']],
  ['Ludwig van Beethoven', ['贝多芬', 'Beethoven']],
  ['Frédéric Chopin', ['肖邦', 'Chopin']],
  ['Johann Pachelbel', ['帕赫贝尔', 'Pachelbel']],
  ['Ryuichi Sakamoto', ['坂本龙一', 'Ryuichi Sakamoto']],
  ['Victor Butzelaar', ['Victor Butzelaar', 'Victor Butzelaar']],
  ['Christopher Larkin', ['Christopher Larkin', 'Christopher Larkin']],
  ['薄彩生', ['薄彩生', '薄彩生']],
]);

/** Generate localized metadata and a readable first page without JavaScript. */
export function singlePage(html, score, lang, scores) {
  const { slug, title, subtitle, author, source, render, revision, rights } = score;
  const zh = lang === 'zh';
  const path = '/scores/' + slug + '/';
  const prefix = origin + (zh ? '/zh' : '');
  const count = render.manifest.pages.length;
  const pages = zh ? count + ' 页' : count + (count === 1 ? ' page' : ' pages');
  const composer = composers.get(author?.en);
  const format = subtitle?.[lang];
  const scoreType =
    {
      'bach-bwv-846-harmony': zh ? '钢琴谱与和弦标记' : 'Piano with chord symbols',
      'bach-bwv-846-jianpu': zh ? '钢琴双手简谱' : 'Piano Jianpu (numbered notation)',
    }[slug] ?? format;
  const credits = [author?.[lang], source?.[lang], format, pages].filter(Boolean).join(' · ');
  const heading = composer
    ? zh
      ? composer[0] + '《' + title.zh + '》'
      : title.en + ' by ' + composer[1]
    : title[lang];
  const name = zh
    ? [heading, scoreType === '钢琴独奏' ? '钢琴独奏谱' : scoreType, '在线试听与练习']
        .filter(Boolean)
        .join(' - ') + ' | Ossia'
    : [heading, scoreType, 'Sheet Music'].filter(Boolean).join(' – ') + ' | Ossia';
  const description = zh
    ? `《${title.zh}》 · ${credits}。在浏览器中查看乐谱、慢速播放或循环练习选段。`
    : `${title.en} · ${credits}. Play the score online, adjust the tempo or loop a passage for practice.`;
  const image = path + 'pages/1.svg?v=' + encodeURIComponent(revision);
  const cases = Object.entries(guides).filter(([, guide]) => guide.score === slug);
  const group = editions.find((items) => items.includes(slug));
  const related = scores.filter((item) => item.slug !== slug && group?.includes(item.slug));
  const alternate = title[zh ? 'en' : 'zh'];
  const metadata = head(path, lang, name, description, {
    '@type': 'CreativeWork',
    '@id': prefix + path,
    name: title[lang],
    image: origin + image,
    isPartOf: { '@type': 'CollectionPage', url: prefix + '/scores/' },
    ...(cases.length && {
      subjectOf: cases.map(([url, guide]) => ({
        '@type': 'TechArticle',
        url: prefix + url,
        headline: guide[lang].title,
      })),
    }),
    exampleOfWork: {
      '@type': 'MusicComposition',
      name: title[lang],
      ...(alternate !== title[lang] && { alternateName: alternate }),
      ...(composer
        ? { composer: { '@type': 'Person', name: author[lang] } }
        : { creditText: author?.[lang] }),
      ...(related.length && {
        workExample: related.map((item) => ({
          '@id': prefix + '/scores/' + item.slug + '/',
        })),
      }),
    },
  });
  const note = rights?.adaptation?.[lang];
  return html
    .replace('<!-- score-metadata -->', () => metadata)
    .replace(
      '<!-- score-summary -->',
      () =>
        `<main class="score-summary">
      <a href="../">${zh ? '在线乐谱' : 'Online scores'}</a>
      <h1>${escapeHtml(title[lang])}</h1>
      <p>${escapeHtml(description)}</p>
      ${note ? `<p>${escapeHtml(note)}</p>` : ''}
      <img src="${zh ? '../../../' : '../../'}${image.slice(1)}" alt="${escapeHtml(title[lang])} – ${zh ? '第 1 页' : 'Page 1'}">
    </main>`,
    );
}

/** Enumerate public HTML routes only, excluding assets and the viewer template. */
export function discoveryFiles(scores) {
  const paths = [...Object.keys(pages), ...scores.map(({ slug }) => '/scores/' + slug + '/')];
  const entries = paths
    .flatMap((path) => [path, '/zh' + path])
    .map((path) => `  <url><loc>${origin}${path}</loc></url>`);
  return {
    'sitemap.xml': `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${entries.join('\n')}
</urlset>\n`,
    'robots.txt': `User-agent: *\nAllow: /\n\nSitemap: ${origin}/sitemap.xml\n`,
  };
}
