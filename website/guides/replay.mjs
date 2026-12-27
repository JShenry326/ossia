import { escapeHtml } from '../seo.mjs';

export function replayContent(example, lang) {
  const t = (zh, en) => (lang === 'zh' ? zh : en);
  const local = (value) => escapeHtml(value[lang]);
  const score = '../../scores/' + example.score + '/';

  function picture({ file, width, height, label, focus }, mark = true) {
    const src = '../../assets/' + example.score + '/' + file + '.png';
    return `<figure><a href="${src}" data-lightbox><img width="${width}" height="${height}" src="${src}" alt="${local(label)}">${mark && focus ? `<i style="left:${focus}%" aria-hidden="true"></i>` : ''}</a></figure>`;
  }
  function renderBlock(block) {
    if (block.tool) {
      return `<details class="activity ${block.local ? 'local' : 'ossia'}">
        <summary><span>${local(block.label)}</span><code>${escapeHtml(block.tool)}</code></summary>
        <p>${local(block.detail)}</p>
      </details>`;
    }
    if (block.gallery)
      return `<details open class="gallery"><summary>${t('查看了 2 张谱图', 'Viewed 2 score images')}</summary><div>${block.gallery.map((img) => picture(img, false)).join('')}</div></details>`;
    if (block.table)
      return `<table>${block.table.map(([name, value], i) => `<tr><th scope="${i ? 'row' : 'col'}">${local(name)}</th>${i ? `<td>${local(value)}</td>` : `<th scope="col">${local(value)}</th>`}</tr>`).join('')}</table>`;
    if (block.images) {
      const switcher =
        block.images.length > 1
          ? `<div class="variants" hidden>${block.images.map((img, j) => `<button type="button" data-variant="${j}">${local(img.label)}</button>`).join('')}</div>`
          : '';
      return `<div class="artifact">${switcher}${block.images.map((img) => picture(img)).join('')}${block.result ? `<a class="listen" href="${score}">${t('体验完整乐谱', 'Explore the full score')}</a>` : ''}</div>`;
    }
    return `<p>${local(block)}</p>`;
  }
  const rounds = example.rounds
    .map(
      (round, i) => `<section class="round" id="step-${i + 1}">
    <h2 class="sr-only">${local(round.title)}</h2>
    ${
      round.prompt
        ? `<div class="request">
       ${round.attachment ? `<strong class="attachment">${escapeHtml(round.attachment)}</strong>` : ''}
       <p id="${i ? 'prompt-' + (i + 1) : 'prompt'}">${local(round.prompt)}</p>
     </div>`
        : ''
    }
     <div class="answer">${round.blocks.map(renderBlock).join('')}</div>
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
