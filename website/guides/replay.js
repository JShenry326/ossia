const back = document.querySelector('.guide-back');
back.addEventListener('click', (event) => {
  if (event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  // Only traverse history when the preceding entry is this language's list.
  const nav = window.navigation;
  const previous = nav
    ? nav.entries()[nav.currentEntry.index - 1]?.url
    : history.length > 1 && document.referrer;
  if (!previous) return;
  const url = new URL(previous);
  if (url.origin !== location.origin || url.pathname !== back.pathname) return;
  event.preventDefault();
  history.back();
});

if (
  'IntersectionObserver' in window &&
  matchMedia('(prefers-reduced-motion: no-preference)').matches
) {
  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (!entry.isIntersecting) continue;
      entry.target.classList.add('arrived');
      observer.unobserve(entry.target);
    }
  });
  document
    .querySelectorAll('.conversation .request, .conversation .answer > *')
    .forEach((message) => observer.observe(message));
}
