import { track } from './analytics.js';
import { rememberLanguage } from './language.ts';
import { setupLightbox } from './lightbox.js';
const language = document.querySelector('.language');
const languageButton = language.querySelector('.language-trigger');
const options = language.querySelector('#language-options');
const page = document.documentElement.dataset.page;
const navToggle = document.querySelector('.nav-toggle');
const navigation = document.querySelector('.nav');
const dialog = document.querySelector('.lightbox');

const caseTabs = Array.from(document.querySelectorAll('.cases [role="tab"]'));

function activateCaseTab(panelId, { focus = false, updateHash = false } = {}) {
  const nextTab = caseTabs.find((tab) => tab.getAttribute('aria-controls') === panelId);
  if (!nextTab) return false;
  if (updateHash) {
    // Measure before a shorter group changes the sticky bar's position.
    const panel = document.querySelector('.case-group:not([hidden])');
    const tabs = nextTab.closest('[role="tablist"]');
    const offset = panel.getBoundingClientRect().top - tabs.getBoundingClientRect().bottom;
    if (offset < 0) window.scrollBy({ top: offset, behavior: 'instant' });
  }
  for (const tab of caseTabs) {
    const selected = tab === nextTab;
    tab.setAttribute('aria-selected', String(selected));
    tab.tabIndex = selected ? 0 : -1;
    const panel = document.getElementById(tab.getAttribute('aria-controls'));
    if (panel) panel.hidden = !selected;
  }
  if (focus) nextTab.focus({ preventScroll: true });
  if (updateHash && location.hash !== '#' + panelId) {
    history.replaceState(null, '', '#' + panelId);
  }
  return true;
}

for (const [index, tab] of caseTabs.entries()) {
  tab.addEventListener('click', () => {
    activateCaseTab(tab.getAttribute('aria-controls'), { updateHash: true });
  });
  tab.addEventListener('keydown', (event) => {
    let targetIndex;
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
      targetIndex = (index + 1) % caseTabs.length;
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
      targetIndex = (index - 1 + caseTabs.length) % caseTabs.length;
    } else if (event.key === 'Home') {
      targetIndex = 0;
    } else if (event.key === 'End') {
      targetIndex = caseTabs.length - 1;
    } else {
      return;
    }
    event.preventDefault();
    const targetTab = caseTabs[targetIndex];
    activateCaseTab(targetTab.getAttribute('aria-controls'), { focus: true, updateHash: true });
  });
}

const returning = performance.getEntriesByType('navigation')[0]?.type === 'back_forward';
if (caseTabs.length) {
  for (const link of document.querySelectorAll('.case-guide')) {
    link.addEventListener('click', (event) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      history.replaceState({ ...history.state, caseScroll: window.scrollY }, '');
    });
  }
  window.addEventListener('pageshow', (event) => {
    const top = history.state?.caseScroll;
    if (top == null || (!event.persisted && !returning)) return;
    // Cancel any smooth scroll started by the category fragment on traversal.
    requestAnimationFrame(() => window.scrollTo({ top, behavior: 'instant' }));
  });
}

// Preserve links to sections of the original single-page site.
function resolveAnchor({ restoring = false } = {}) {
  if (!location.hash || document.documentElement.hasAttribute('data-redirecting')) return;
  const raw = location.hash.slice(1);
  const base = raw.replace(/-(en|zh)$/, '');
  const aliases = new Map([
    ['mac', 'guide'],
    ['macos', 'mac-install'],
    ['windows', 'win'],
  ]);
  const id = aliases.get(base) ?? base;
  if (
    (page === 'intro' || page === 'download') &&
    ['updates', 'omr', 'audio-transcription', 'faq'].includes(id)
  ) {
    const url = new URL(page === 'intro' ? './faq/' : '../faq/', location.href);
    url.search = location.search;
    if (id !== 'faq') url.hash = id;
    location.replace(url);
    return;
  }
  if (page === 'intro') {
    const downloadSections = [
      'download',
      'guide',
      'requirements',
      'mac-install',
      'win',
      'agent',

      'check',
      'xattr',
    ];
    let destination;
    if (id === 'cases' || id.startsWith('cases-')) destination = 'cases';
    if (downloadSections.includes(id)) destination = 'download';
    if (destination) {
      const url = new URL('./' + destination + '/', location.href);
      url.search = location.search;
      if (id !== destination) url.hash = id;
      location.replace(url);
      return;
    }
  }
  if (caseTabs.length && activateCaseTab(id)) {
    if (id !== raw) history.replaceState(null, '', '#' + id);
    // History traversal restores the viewport after the matching panel is visible.
    if (restoring) return;
    const casesSection = document.getElementById('cases');
    if (casesSection) requestAnimationFrame(() => casesSection.scrollIntoView());
    return;
  }
  const target = document.getElementById(id);
  if (target && id !== raw) {
    history.replaceState(null, '', '#' + id);
    requestAnimationFrame(() => target.scrollIntoView());
  }
}
resolveAnchor({ restoring: returning });
window.addEventListener('hashchange', () => resolveAnchor());

function disclosure(button, panel) {
  function setOpen(open) {
    button.setAttribute('aria-expanded', String(open));
  }
  button.addEventListener('click', () => setOpen(button.getAttribute('aria-expanded') !== 'true'));
  function dismiss(event) {
    if (!panel.contains(event.target) && !button.contains(event.target)) setOpen(false);
  }
  document.addEventListener('click', dismiss);
  document.addEventListener('focusin', dismiss);
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && button.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      button.focus();
    }
  });
  return setOpen;
}
window.addEventListener('pageshow', (event) => {
  if (!event.persisted) return;
  toggleNavigation(false);
  toggleLanguage(false);
});
const mobile = window.matchMedia('(max-width: 900px)');
const toggleNavigation = disclosure(navToggle, navigation);
mobile.addEventListener('change', () => toggleNavigation(false));
const toggleLanguage = disclosure(languageButton, options);
for (const option of options.querySelectorAll('button')) {
  option.addEventListener('click', () => {
    rememberLanguage(option.dataset.language);
    if (option.dataset.language !== document.documentElement.lang) {
      const home = new URL(document.querySelector('.brand').href);
      const path = location.pathname.slice(home.pathname.length);
      const target = new URL(option.dataset.language === 'zh' ? 'zh/' : '../', home);
      target.pathname += path;
      target.search = location.search;
      target.hash = location.hash;
      location.assign(target);
    }
    toggleLanguage(false);
    languageButton.focus();
  });
}
setupLightbox(dialog);
document.querySelectorAll('[data-copy]').forEach((button) => {
  let resetTimer;
  const label = button.querySelector('[data-i18n]') ?? button;
  const original = label.textContent;
  button.addEventListener('click', async () => {
    const text = document.getElementById(button.dataset.copy).textContent.trim();

    try {
      if (navigator.clipboard && window.isSecureContext) await navigator.clipboard.writeText(text);
      else {
        const area = document.createElement('textarea');
        area.value = text;
        area.setAttribute('readonly', '');
        area.style.position = 'fixed';
        area.style.opacity = '0';
        document.body.append(area);
        area.select();
        const copied = document.execCommand('copy');
        area.remove();
        if (!copied) throw new Error('copy failed');
      }
      button.classList.add('is-copied');
      if (button.closest('.setup-composer')) {
        track('setup_prompt_copy', { placement: button.closest('.hero') ? 'intro' : 'download' });
      }
      label.textContent = button.closest('main').lang === 'zh' ? '已复制' : 'Copied';
    } catch {
      button.classList.remove('is-copied');
      label.textContent = button.closest('main').lang === 'zh' ? '复制失败' : 'Copy failed';
    }
    clearTimeout(resetTimer);
    resetTimer = setTimeout(() => {
      button.classList.remove('is-copied');
      label.textContent = original;
    }, 1400);
  });
});

const features = document.querySelector('#features');
if (features) {
  const stage = features.querySelector('.feature-stage');
  const steps = [...features.querySelectorAll('.feature-list > li')];
  // Keep each shot's space in the stacked grid without fetching all tabs at once.
  for (const step of steps.slice(1)) {
    const image = step.querySelector('img');
    image.parentElement.style.aspectRatio =
      image.getAttribute('width') + ' / ' + image.getAttribute('height');
    image.hidden = true;
  }
  const controls = [...features.querySelectorAll('.feature-controls button')];
  const motion = matchMedia(
    '(min-width: 901px) and (min-height: 620px) and (prefers-reduced-motion: no-preference)',
  );
  // Keep a fast flick from starting a sequence of overlapping fades.
  const settleMs = 150;
  const minHoldMs = 850;
  let pending;
  let target = -1;
  let lastChange = -Infinity;
  let current = -1;
  function select(index) {
    clearTimeout(pending);
    target = index;
    if (current === index) return;
    lastChange = performance.now();
    current = index;
    const image = steps[index].querySelector('img');
    image.hidden = false;
    image.parentElement.style.removeProperty('aspect-ratio');
    steps.forEach((step, i) => {
      step.inert = i !== index;
      step.classList.toggle('is-active', i === index);
      controls[i].setAttribute('aria-pressed', String(i === index));
    });
  }
  function sync() {
    if (!motion.matches) return;
    const { top, height } = features.getBoundingClientRect();
    const range = height - stage.offsetHeight;
    const progress = Math.max(
      0,
      Math.min(1, (parseFloat(getComputedStyle(stage).top) - top) / range),
    );
    const position = progress * steps.length;
    const index = Math.min(steps.length - 1, Math.floor(position));
    if (target !== index) {
      clearTimeout(pending);
      target = index;
      if (current !== target) {
        const delay = Math.max(settleMs, minHoldMs - (performance.now() - lastChange));
        pending = setTimeout(() => select(index), delay);
      }
    }
    stage.style.setProperty('--drift', (position - index - 0.5) * -24 + 'px');
  }
  function layout() {
    features.classList.toggle('is-pinned', motion.matches);
    if (motion.matches) sync();
    else {
      select(current);
      stage.style.removeProperty('--drift');
    }
  }
  controls.forEach((button, i) =>
    button.addEventListener('click', () => {
      select(i);
      if (!motion.matches) return;
      const range = features.offsetHeight - stage.offsetHeight;
      const start =
        features.getBoundingClientRect().top + scrollY - parseFloat(getComputedStyle(stage).top);
      scrollTo({ top: start + (range * (i + 0.5)) / steps.length, behavior: 'instant' });
      sync();
    }),
  );
  features.classList.add('is-ready');
  select(0);
  layout();
  motion.addEventListener('change', layout);
  window.addEventListener('resize', sync);
  window.addEventListener('scroll', sync, { passive: true });
}
