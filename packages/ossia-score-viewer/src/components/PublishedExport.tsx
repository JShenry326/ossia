import { useCallback, useState } from 'react';

import type { DrawingStroke, Reverb } from '../generated/protocol.ts';
import { useExportPreview } from '../hooks/useExportPreview.ts';
import { useI18n } from '../i18n.tsx';
import type { ViewerScore } from '../source.ts';
import { loadRenderPage } from '../utils/renderCache.ts';
import { ExportDialog } from './ExportDialog.tsx';
import { defaultExportSettings } from './exportSettings.ts';

/** Load published pages without an editor backend or persistent export preferences. */
export function PublishedExport({
  score,
  open,
  onClose,
  downloadHref,
  strokes,
  maxMeasure,
  scoreReverb,
}: {
  score: ViewerScore;
  scoreReverb: Reverb | undefined;
  open: boolean;
  onClose: () => void;
  downloadHref: string;
  strokes: DrawingStroke[];
  maxMeasure?: number;
}) {
  const { language } = useI18n();
  const [settings, setSettings] = useState(defaultExportSettings);
  const title = language === 'zh-CN' ? score.title.zh : score.title.en;
  // Subscribe to the same prioritized queue and immutable page cache as the score.
  const loadPage = useCallback(
    async (key: string, page: number, signal: AbortSignal) => {
      const svg = await loadRenderPage(score, key, page, signal, page);
      return new Blob([svg], { type: 'image/svg+xml' });
    },
    [score],
  );
  const preview = useExportPreview(open, score.render, loadPage);

  return (
    <ExportDialog
      mode="preview"
      open={open}
      onClose={onClose}
      settings={settings}
      onSettingsChange={setSettings}
      defaultFileName={title}
      scoreReverb={scoreReverb}
      downloadHref={downloadHref}
      measureAvailability={maxMeasure || null}
      preview={{ ...preview, strokes }}
    />
  );
}
