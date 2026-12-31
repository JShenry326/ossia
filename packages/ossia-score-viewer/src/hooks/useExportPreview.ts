import { useEffect, useMemo, useState } from 'react';

import { describe } from '../errors.ts';
import type { RenderReference, ScorePlayback } from '../generated/protocol.ts';

/** Last selectable measure across all playback systems, including repeats. */
export function lastExportMeasure(systems: ScorePlayback['systems']) {
  return systems.reduce((last, system) => Math.max(last, system.measureEnd), 0);
}

/** Manage page images for one dialog opening. Each host supplies its own page transport. */
export function useExportPreview(
  open: boolean,
  render: RenderReference | null,
  loadPage: (key: string, page: number, signal: AbortSignal) => Promise<Blob>,
) {
  const [attempt, setAttempt] = useState(0);
  const [result, setResult] = useState<{
    key: string;
    urls: Record<number, string>;
    error: string;
  }>();
  const key = render?.renderKey;
  const pages = render?.manifest.pages;
  const pageNumbers = useMemo(
    () => pages?.map(({ page }) => page).sort((a, b) => a - b) ?? [],
    [pages],
  );

  useEffect(() => {
    setResult(undefined);
    if (!open || !key || !pageNumbers.length) return;
    const controller = new AbortController();
    const { signal } = controller;
    const urls: Record<number, string> = {};
    Promise.all(pageNumbers.map((page) => loadPage(key, page, signal)))
      .then((blobs) => {
        if (signal.aborted) return;
        for (const [index, blob] of blobs.entries()) {
          urls[pageNumbers[index]!] = URL.createObjectURL(blob);
        }
        setResult({ key, urls, error: '' });
      })
      .catch((reason) => {
        if (signal.aborted) return;
        controller.abort();
        setResult({ key, urls: {}, error: describe(reason) });
      });
    return () => {
      controller.abort();
      Object.values(urls).forEach((url) => URL.revokeObjectURL(url));
    };
  }, [open, key, pageNumbers, loadPage, attempt]);

  const current = result?.key === key ? result : undefined;
  return {
    pageNumbers,
    previewUrls: current?.urls ?? {},
    previewError: current?.error ?? '',
    previewLoading: open && pageNumbers.length > 0 && !current,
    retry: () => setAttempt((value) => value + 1),
  };
}
