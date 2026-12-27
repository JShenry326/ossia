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
