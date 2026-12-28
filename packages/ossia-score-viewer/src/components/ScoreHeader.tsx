import { useLayoutEffect, useState, type ComponentProps, type ReactNode } from 'react';

import { ScoreExportButton } from './ScoreExportButton.tsx';
import { ScoreHeaderActions } from './ScoreHeaderActions.tsx';
import { ScoreHelpDialog } from './ScoreHelpDialog.tsx';
import { ScoreQrCode } from './ScoreQrCode.tsx';
import { ScoreSettingsPanel } from './ScoreSettingsPanel.tsx';

interface ScoreActions {
  qrUrl: string | null;
  settings: ComponentProps<typeof ScoreSettingsPanel>;
  exportDisabled?: boolean;
  renderExport: (props: { open: boolean; onClose: () => void }) => ReactNode;
}

interface ScoreHeaderProps {
  mode: 'published' | 'editor';
  documentControls: ReactNode;
  children: ReactNode;
  versionControl: ReactNode;
  scoreInfo?: ReactNode;
  comparisonActions?: ReactNode;
  actions?: ScoreActions;
}

/** Shared score bar. The host supplies document and version controls and the export data source. */
export function ScoreHeader({
  mode,
  documentControls,
  children,
  versionControl,
  scoreInfo,
  comparisonActions,
  actions,
}: ScoreHeaderProps) {
  const [overflowOpen, setOverflowOpen] = useState(false);
  const [qrOpen, setQrOpen] = useState(false);
  const [exportOpen, setExportOpen] = useState(false);
  const published = mode === 'published';
  const available = comparisonActions ? undefined : actions;
  const qrUrl = available?.qrUrl;
  const hasActions = !!available;
  useLayoutEffect(() => {
    if (!qrUrl) setQrOpen(false);
    if (!hasActions) {
      setOverflowOpen(false);
      setExportOpen(false);
    }
  }, [qrUrl, hasActions]);

  const buttons = [<ScoreHelpDialog key="help" localAnnotations={published} />];
  if (available) {
    buttons.unshift(
      <ScoreExportButton
        key="export"
        disabled={available.exportDisabled}
        onClick={() => {
          // Dismiss the popover so Escape belongs to the modal.
          setOverflowOpen(false);
          setExportOpen(true);
        }}
      />,
      <ScoreQrCode
        key="qr"
        url={available.qrUrl}
        publicLink={published}
        open={qrOpen}
        onOpenChange={setQrOpen}
      />,
      <ScoreSettingsPanel key="settings" {...available.settings} />,
    );
  }

  return (
    <>
      <header
        className="bar score-topbar"
        data-score-info={scoreInfo ? true : undefined}
        data-comparing={comparisonActions ? true : undefined}
      >
        <div className="score-document-controls">
          {documentControls}
          {scoreInfo}
        </div>
        <div className="score-feature-slot">{children}</div>
        {comparisonActions ? (
          <div className="topbar-right">{comparisonActions}</div>
        ) : (
          <ScoreHeaderActions
            versionControl={versionControl}
            preferCompactVersion={!!scoreInfo}
            actions={buttons}
            qrOpen={qrOpen}
            overflowOpen={overflowOpen}
            setOverflowOpen={setOverflowOpen}
          />
        )}
      </header>
      {/* The dialog stays mounted when its trigger moves into or out of overflow. */}
      {available?.renderExport({ open: exportOpen, onClose: () => setExportOpen(false) })}
    </>
  );
}
