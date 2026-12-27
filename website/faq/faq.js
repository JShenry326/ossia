function reveal() {
  const target = document.getElementById(location.hash.slice(1));
  if (!target?.closest('.faq')) return;
  const question = target.closest('details');
  if (question) question.open = true;
  (question ?? target).scrollIntoView({ behavior: 'instant' });
}
window.addEventListener('hashchange', reveal);
reveal();

for (const question of document.querySelectorAll('.faq details')) {
  question.addEventListener('toggle', () => {
    if (question.open) {
      if (question.contains(document.getElementById(location.hash.slice(1)))) return;
      history.replaceState(null, '', '#' + question.id);
    } else if (question.contains(document.getElementById(location.hash.slice(1))))
      history.replaceState(null, '', location.pathname + location.search);
  });
}

const links = [...document.querySelectorAll('.faq .manual-nav a')];
const sections = links.map((link) => document.querySelector(link.hash));
let active;
function highlightSection() {
  const atEnd = window.scrollY + window.innerHeight >= document.documentElement.scrollHeight - 1;
  const current = atEnd
    ? sections.at(-1)
    : (sections.findLast(
        (section) =>
          section.getBoundingClientRect().top <=
          parseFloat(getComputedStyle(section).scrollMarginTop) + 1,
      ) ?? sections[0]);
  if (active === current) return;
  active = current;
  for (const link of links) {
    const selected = link.hash === '#' + current.id;
    link.classList.toggle('is-active', selected);
    if (selected) link.setAttribute('aria-current', 'location');
    else link.removeAttribute('aria-current');
  }
}
window.addEventListener('scroll', highlightSection);
window.addEventListener('resize', highlightSection);
new ResizeObserver(highlightSection).observe(document.querySelector('.faq .manual-body'));
highlightSection();
