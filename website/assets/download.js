import './manual-nav.js';
import { track } from './analytics.js';
import { detectInstallerTarget } from './site-platform.js';
const OSSIA_FEED_ORIGIN = 'https://ossia-releases.maisow.com';
const GITHUB_RELEASES_PAGE = 'https://github.com/micooz/ossia/releases';
const INSTALLERS = {
  'darwin-arm64': 'ossia-darwin-arm64.dmg',
  'darwin-amd64': 'ossia-darwin-amd64.dmg',
  'windows-amd64': 'ossia-windows-amd64.exe',
};
const sourceButtons = [...document.querySelectorAll('[data-download-source]')];
const downloadLinks = [...document.querySelectorAll('[data-download-target]')];
const sourceHints = [...document.querySelectorAll('[data-source-hint]')];

let downloadSource = 'github';

function renderDownloads() {
  sourceButtons.forEach((button) => {
    const active = button.dataset.downloadSource === downloadSource;
    button.classList.toggle('is-active', active);
    button.setAttribute('aria-pressed', String(active));
  });
  sourceHints.forEach((hint) => {
    hint.hidden = hint.dataset.sourceHint !== downloadSource;
  });
  downloadLinks.forEach((link) => {
    const target = link.dataset.downloadTarget;
    const file = INSTALLERS[target];
    link.href =
      downloadSource === 'ossia'
        ? `${OSSIA_FEED_ORIGIN}/${target}/latest/${file}`
        : `${GITHUB_RELEASES_PAGE}/latest/download/${file}`;
  });
}

renderDownloads();
downloadLinks.forEach((link) => {
  link.addEventListener('click', () => {
    track('installer_click', {
      platform_target: link.dataset.downloadTarget,
      download_source: downloadSource,
    });
  });
});
sourceButtons.forEach((button) => {
  button.addEventListener('click', () => {
    downloadSource = button.dataset.downloadSource;
    renderDownloads();
  });
});
void detectInstallerTarget(navigator.userAgentData).then((target) => {
  if (target) document.querySelector(`[data-current-chip="${target}"]`).hidden = false;
});
