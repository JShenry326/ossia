const links = [...document.querySelectorAll('.manual-nav a[href^="#"]')];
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
new ResizeObserver(highlightSection).observe(document.querySelector('.manual-body'));
highlightSection();
