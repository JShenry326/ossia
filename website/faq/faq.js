import '../assets/manual-nav.js';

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
