for (const group of document.querySelectorAll('.conversation .variants')) {
  const buttons = [...group.querySelectorAll('button')];
  const figures = group.parentElement.querySelectorAll('figure');
  function choose(index) {
    buttons.forEach((button, i) => {
      button.setAttribute('aria-pressed', String(i === index));
      figures[i].hidden = i !== index;
    });
  }
  choose(buttons.length - 1);
  group.hidden = false;
  buttons.forEach((button, i) => button.addEventListener('click', () => choose(i)));
}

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
