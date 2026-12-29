import { useCallback, useEffect, useRef, useState } from 'react';

import type { DrawingStroke, Reverb, SelectionAnnotation } from '../generated/protocol.ts';
import { useExportPreview } from '../hooks/useExportPreview.ts';
import { useI18n } from '../i18n.tsx';
import type { ViewerScore } from '../source.ts';
import { exportBaseName, triggerUrlDownload } from '../utils/exportDownload.ts';
import type { PackageRequest } from '../utils/package.worker.ts';
import { loadRenderPage } from '../utils/renderCache.ts';
import { ExportDialog } from './ExportDialog.tsx';
import { defaultExportSettings, type ExportSettings } from './exportSettings.ts';

/** Load published pages without an editor backend or persistent export preferences. */
export function PublishedExport({
  score,
  open,
  onClose,
  downloadHref,
  annotations,
  strokes,
  maxMeasure,
  scoreReverb,
}: {
  score: ViewerScore;
  scoreReverb: Reverb | undefined;
  open: boolean;
  onClose: () => void;
  downloadHref: string;
  annotations: SelectionAnnotation[];
  strokes: DrawingStroke[];
  maxMeasure?: number;
}) {
  const { language, t } = useI18n();
  const [settings, setSettings] = useState<ExportSettings>(() =>
    score.packageUrl ? defaultExportSettings : { ...defaultExportSettings, format: 'pdf' },
  );
  const title = language === 'zh-CN' ? score.title.zh : score.title.en;
  const [status, setStatus] = useState<'idle' | 'exporting' | 'failed'>('idle');
  const active = useRef<(() => void) | null>(null);
  useEffect(() => () => active.current?.(), []);

  function download() {
    if (!score.packageUrl || active.current) return;
    const name = exportBaseName(settings.fileName ?? title) + '.ossia';
    const { includeAnnotations, includeDrawing } = settings.packageOptions;
    if (!includeAnnotations && !includeDrawing) {
      triggerUrlDownload(score.packageUrl.href, name);
      return;
    }
    setStatus('exporting');
    function finish(blob: Blob | null) {
      active.current?.();
      active.current = null;
      setStatus(blob ? 'idle' : 'failed');
      if (!blob) return;
      const url = URL.createObjectURL(blob);
      triggerUrlDownload(url, name);
      setTimeout(() => URL.revokeObjectURL(url), 30000);
    }
    try {
      const worker = new Worker(new URL('../utils/package.worker.ts', import.meta.url), {
        type: 'module',
      });
      const timeout = window.setTimeout(() => finish(null), 60000);
      active.current = () => {
        window.clearTimeout(timeout);
        worker.terminate();
      };
      worker.onmessageerror = worker.onerror = () => finish(null);
      worker.onmessage = ({ data }: MessageEvent<Blob | null>) => finish(data);
      worker.postMessage({
        url: score.packageUrl.href,
        sourceHash: score.render.manifest.sourceHash,
        annotations: includeAnnotations ? annotations : undefined,
        strokes: includeDrawing ? strokes : undefined,
      } satisfies PackageRequest);
    } catch {
      finish(null);
    }
  }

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
      onClose={() => {
        setStatus('idle');
        onClose();
      }}
      settings={settings}
      onSettingsChange={(next) => {
        if (status === 'failed') setStatus('idle');
        setSettings(next);
      }}
      defaultFileName={title}
      scoreReverb={scoreReverb}
      downloadHref={downloadHref}
      onDownload={score.packageUrl ? download : undefined}
      exporting={status === 'exporting'}
      failure={
        status === 'failed' &&
        settings.format === 'ossia' && (
          <div className="export-error" role="alert">
            {t('packageExportFailed')}
          </div>
        )
      }
      measureAvailability={maxMeasure || null}
      preview={{ ...preview, strokes }}
    />
  );
}
