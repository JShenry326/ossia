/** Only explicit language selections should override the browser on future visits. */
export function rememberLanguage(language: string) {
  try {
    localStorage.setItem('ossia-site-language', language);
  } catch {
    // The selected URL still works when storage is blocked.
  }
}
