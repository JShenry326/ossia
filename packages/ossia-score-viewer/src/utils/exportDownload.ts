/** Keep the suggested name portable across desktop filesystems. */
export function exportBaseName(fileName: string) {
  const base = fileName
    .trim()
    .replace(/[\\/:*?"<>|]+/g, '-')
    .replace(/[. ]+$/g, '');
  return base || 'score';
}

/** Download the static publication or completed job without buffering it in JS. */
export function triggerUrlDownload(url: string, fileName: string) {
  const link = document.createElement('a');
  link.href = url;
  link.download = fileName;
  link.rel = 'noopener';
  document.body.append(link);
  link.click();
  link.remove();
}
