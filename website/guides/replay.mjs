import { readFileSync } from 'node:fs';

import { escapeHtml } from '../seo.mjs';

// Slurs, dynamics and lyrics can extend across the midpoint between systems.
// Crop inside the widest clear band between the two staves.
function systemBreak(elements, start, end) {
  const bands = elements
    .map((el) => el.bounds)
    .filter((b) => b.y1 > start && b.y0 < end)
    .sort((a, b) => a.y0 - b.y0);
  let cursor = start;
  let widest = 0;
  let cut = (start + end) / 2;
  for (const { y0, y1 } of [...bands, { y0: end, y1: end }]) {
    if (y0 - cursor > widest) {
      widest = y0 - cursor;
      cut = (y0 + cursor) / 2;
    }
    cursor = Math.max(cursor, y1);
  }
  return cut;
}

/** Frame a published score's opening system using its viewer geometry. */
export function openingViewport(slug) {
  const file = new URL(`../public/scores/${slug}/geometry.json`, import.meta.url);
  const { viewBox, staves, elements } = JSON.parse(readFileSync(file, 'utf8')).pages[0];
  const width = viewBox.x1 - viewBox.x0;
  const height = viewBox.y1 - viewBox.y0;
  const first = staves[0];
  const system = staves.filter((staff) => staff.systemIndex === first.systemIndex);
  const last = Math.max(...system.map((staff) => staff.bounds.y1));
  const next = staves.find((staff) => staff.bounds.y0 > last);
  // Leave room for tempo, chord symbols and dynamics outside the staff.
  const header = elements.filter(
    (el) => el.region.elementKind.startsWith('header-') && el.bounds.y1 < first.bounds.y0,
  );
  const top = Math.max(first.bounds.y0 - 9, viewBox.y0, ...header.map((el) => el.bounds.y1));
  const boundary = next
    ? systemBreak(elements, last, next.bounds.y0)
    : Math.min(last + 9, viewBox.y1);
  // Trim excess inter-system space without cutting off low notes or markings.
  const below = elements.map((el) => el.bounds.y1).filter((y) => y > last && y <= boundary);
  const bottom = below.length ? Math.min(boundary, Math.max(...below) + 2) : boundary;
  const crop = bottom - top;
  // object-position is relative to the part of the page outside the crop.
  const position = height > crop ? (top - viewBox.y0) / (height - crop) : 0;
  return `--ratio: ${(width / crop).toFixed(6)}; --position: ${(position * 100).toFixed(4)}%`;
}

/** Render the full conversation in the selected language, including no-script previews. */
export function replayContent(example, lang) {
  const t = (zh, en) => (lang === 'zh' ? zh : en);
  const local = (value) => escapeHtml(value[lang]);
  function attachment({ name, src, alt }) {
    if (src)
      return `<a class="image-attachment" href="${src}" data-lightbox>
      <img src="${src}" width="700" height="967" alt="${local(alt)}">
      <span>${escapeHtml(name)}</span>
    </a>`;
    return `<strong class="attachment" data-format="${escapeHtml(name.split('.').at(-1).toUpperCase())}">${escapeHtml(name)}</strong>`;
  }
  function scoreLink() {
    return `<a class="listen" href="../../scores/${example.score}/" target="_blank" rel="noopener">${t('体验完整乐谱', 'Explore the full score')}</a>`;
  }
  function resultPreview() {
    const src = `/scores/${example.score}/pages/1.svg`;
    return `<div class="artifact">
      <figure class="preview">
        <img class="score-excerpt" style="${openingViewport(example.score)}" loading="lazy" src="${src}" alt="${escapeHtml(example[lang].title)} · ${t('乐谱开头', 'Opening system')}">
      </figure>
      ${scoreLink()}
    </div>`;
  }

  function picture({ file, width, height, label, focus }, mark = true) {
    const src = '../../assets/' + example.score + '/' + file + '.png';
    return `<figure><img width="${width}" height="${height}" src="${src}" alt="${local(label)}">${mark && focus ? `<i style="left:${focus}%" aria-hidden="true"></i>` : ''}</figure>`;
  }
  function renderBlock(block) {
    if (block.tool) {
      return `<details class="activity ${block.local ? 'local' : 'ossia'}">
        <summary><span>${local(block.label)}</span><code>${escapeHtml(block.tool)}</code></summary>
        <p>${local(block.detail)}${!block.local ? ` <small>${t('工具调用示意', 'Illustrative tool call')}</small>` : ''}</p>
      </details>`;
    }
    if (block.gallery)
      return `<details open class="gallery"><summary>${t('查看了 2 张谱图', 'Viewed 2 score images')}</summary><div>${block.gallery.map((img) => picture(img, false)).join('')}</div></details>`;
    if (block.table)
      return `<table>${block.table.map(([name, value], i) => `<tr><th scope="${i ? 'row' : 'col'}">${local(name)}</th>${i ? `<td>${local(value)}</td>` : `<th scope="col">${local(value)}</th>`}</tr>`).join('')}</table>`;
    if (block.images)
      return `<div class="artifact">${block.images.map((img) => picture(img)).join('')}${block.result && example.score ? scoreLink() : ''}</div>`;
    return `<p>${local(block)}</p>`;
  }
  const rounds = example.rounds
    .map(
      (round, i) => `<section class="round" id="step-${i + 1}">
    <h2 class="sr-only">${local(round.title)}</h2>
    ${
      round.prompt
        ? `<div class="request">
       ${round.attachment ? attachment(round.attachment) : ''}
       <p id="${i ? 'prompt-' + (i + 1) : 'prompt'}">${local(round.prompt)}</p>
     </div>`
        : ''
    }
     <div class="answer">${round.blocks.map(renderBlock).join('')}${example.score && i === example.rounds.length - 1 && !round.blocks.some((block) => block.result) ? resultPreview() : ''}</div>
   </section>`,
    )
    .join('');
  return `<article class="walkthrough">
 <a href="../" class="guide-back">← ${t('全部案例', 'All examples')}</a>
 <header class="guide-title"><h1>${escapeHtml(example[lang].title)}</h1><p>${escapeHtml(example[lang].summary)}</p></header>
 <div class="conversation">${rounds}</div>
 <p class="replay-note">${t('根据真实案例简化展示，实际 Agent 对话可能不同。', 'Simplified from a real example. Your conversation with the agent may differ.')}</p>
 </article>`;
}
