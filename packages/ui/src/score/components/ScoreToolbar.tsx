import { ScoreExportButton } from '@ossia/viewer/components/ScoreExportButton.tsx';
import { useState } from 'react';

import type { RenderReference, Reverb, Version } from '../../generated/protocol.ts';
import type { DrawingController } from '../hooks/useDrawing.ts';
import type { Api } from '../utils/api.ts';
import { ExportDialog } from './ExportDialog.tsx';

export function ScoreToolbar({
  api,
  scoreReverb,
  versions,
  viewingVersionId,
  documentTitle,
  currentRender,
  exportVersionId,
  drawing,
  documentId,
}: {
  api: Api;
  scoreReverb: Reverb | null | undefined;
  versions: Version[];
  viewingVersionId: string | null;
  documentTitle: string;
  currentRender: RenderReference | null;
  exportVersionId: string | null;
  drawing: DrawingController;
  documentId: string;
}) {
  const [exportOpen, setExportOpen] = useState(false);
  const activeVersion = versions.find((version) => version.versionId === viewingVersionId);
  return (
    <>
      <ScoreExportButton disabled={!exportVersionId} onClick={() => setExportOpen(true)} />
      <ExportDialog
        api={api}
        scoreReverb={scoreReverb}
        open={exportOpen}
        onClose={() => setExportOpen(false)}
        documentTitle={documentTitle}
        viewingVersion={activeVersion ?? null}
        exportVersionId={exportVersionId}
        currentRender={currentRender}
        drawing={drawing}
        documentId={documentId}
      />
    </>
  );
}
