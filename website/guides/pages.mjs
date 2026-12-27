import { escapeHtml } from '../seo.mjs';
import { guides } from './catalog.mjs';
import { replayContent } from './replay.mjs';

function prompt(id, body, zh) {
  return `<div class="guide-prompt">
    <div><strong>${id === 'prompt' ? (zh ? '发给 Agent' : 'Ask your agent') : zh ? '继续追问' : 'Follow-up prompt'}</strong>
      <button type="button" data-copy="${id}" aria-live="polite">${zh ? '复制提示词' : 'Copy prompt'}</button>
    </div>
    <p id="${id}">${escapeHtml(body)}</p>
  </div>`;
}

const settings = {
  omr: { zh: '配置乐谱识别', en: 'Set up score transcription' },
  'audio-transcription': { zh: '配置音频转谱', en: 'Set up audio transcription' },
  agent: { zh: '连接 AI Agent', en: 'Connect an AI agent' },
};

/** Render an article with the same relative links in both locales. */
export function guideContent(path, lang) {
  if (guides[path].rounds) return replayContent(guides[path], lang);
  const zh = lang === 'zh';
  const { example, setup, setupStep, [lang]: entry } = guides[path];
  const image = `../../assets/case-${example}.webp`;
  const steps = entry.steps.map(([heading, body], i) => ({
    id: 'step-' + (i + 1),
    heading: escapeHtml(heading),
    body: escapeHtml(body),
  }));
  const sections = steps.map(({ id, heading, body }, index) => {
    const number = index + 1;
    const link =
      number === setupStep
        ? `<a class="guide-setting" href="../../${setup === 'agent' ? 'download' : 'faq'}/#${setup}">${settings[setup][lang]} →</a>`
        : '';
    return `<section id="${id}"><h2><span>${number}.</span> ${heading}</h2><p>${body}</p>${link}</section>`;
  });
  return `<article>
    <a class="guide-back" href="../">← ${zh ? '全部案例' : 'All examples'}</a>
    <header class="guide-title">
      <h1>${escapeHtml(entry.title)}</h1>
      <p>${escapeHtml(entry.summary)}</p>
    </header>
    <div class="guide-example">
      <div>
        <p>${zh ? '先' : 'First, '}<a href="../../download/#guide">${zh ? '安装 Ossia 并连接 AI Agent' : 'install Ossia and connect your AI agent'}</a>${zh ? '。确认文件可以交给所选服务处理后，按自己的素材修改提示词。' : '. Check where your files will be processed, then adapt this prompt to your material.'}</p>
        ${prompt('prompt', entry.prompt, zh)}
      </div>
      <figure>
        <a href="${image}" data-lightbox aria-label="${zh ? '放大查看' : 'Enlarge'} · ${escapeHtml(entry.caption)}"><img src="${image}" alt="${escapeHtml(entry.caption)}"></a>
        <figcaption>${escapeHtml(entry.caption)}</figcaption>
      </figure>
    </div>
    <div class="guide-body">
      <nav aria-label="${zh ? '本页目录' : 'On this page'}">
        <strong>${zh ? '本页目录' : 'On this page'}</strong>
        <ol>${steps.map((s) => `<li><a href="#${s.id}">${s.heading}</a></li>`).join('')}</ol>
        <a href="#review">${zh ? '常见问题' : 'Troubleshooting'}</a>
      </nav>
      <div>
        ${sections.join('')}
        <section id="review">
          <h2>${escapeHtml(entry.issue)}</h2><p>${escapeHtml(entry.fix)}</p>
          ${prompt('follow', entry.follow, zh)}
        </section>
        <aside><h2>${zh ? '更多案例' : 'More examples'}</h2>
          ${Object.entries(guides)
            .filter(([key]) => key !== path)
            .map(
              ([, guide]) => `<a href="../${guide.slug}/">${escapeHtml(guide[lang].title)} →</a>`,
            )
            .join('')}
        </aside>
      </div>
    </div>
  </article>`;
}
