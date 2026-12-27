export const text = (zh, en) => ({ zh, en });
export const action = (tool, label, detail) => ({ tool, label, detail });

export function exchange(title, prompt, ...blocks) {
  return { title, prompt, blocks };
}

export function example(slug, score, title, summary, rounds) {
  return {
    slug,
    score,
    rounds,
    zh: { title: title.zh, summary: summary.zh },
    en: { title: title.en, summary: summary.en },
  };
}
