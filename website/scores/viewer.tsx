import {
  createStaticSource,
  ScoreViewer,
  type ScoreMemorySnapshot,
  type ScoreViewerProps,
} from '@ossia/viewer';

import '@ossia/viewer/style.css';
import { ArrowLeft } from 'lucide-react';
import { useCallback, useRef } from 'react';
import { createRoot } from 'react-dom/client';

import { rememberLanguage } from '../assets/language.ts';
import icon from '../assets/ossia-icon.svg';
import { OpenInOssia } from './OpenInOssia.tsx';

import './actions.css';

const zh = document.documentElement.lang === 'zh';
const manifest = new URL('./manifest.json', location.href);
if (zh) manifest.pathname = manifest.pathname.replace('/zh/scores/', '/scores/');
const source = createStaticSource(manifest);
const scores: ScoreViewerProps['scores'] = JSON.parse(
  document.getElementById('score-list')!.textContent!,
);

function WebsiteViewer() {
  const locale = zh ? 'zh-CN' : 'en-US';
  const snapshot = useRef<(() => Promise<ScoreMemorySnapshot>) | null>(null);
  const onSnapshotReady = useCallback((read: typeof snapshot.current) => {
    snapshot.current = read;
  }, []);
  const back = locale === 'zh-CN' ? '乐谱示例' : 'Scores';
  return (
    <ScoreViewer
      source={source}
      scores={scores}
      locale={locale}
      downloadHref="../../download/"
      onSnapshotReady={onSnapshotReady}
      renderAction={(score) =>
        score.packageUrl && (
          <OpenInOssia
            score={score}
            packageUrl={score.packageUrl}
            zh={locale === 'zh-CN'}
            read={async () => {
              if (!snapshot.current) throw new Error('Score is still loading');
              return snapshot.current();
            }}
          />
        )
      }
      navigation={
        <a className="examples-back" href="../" aria-label={back} title={back}>
          <img src={icon} width={26} height={26} alt="Ossia" />
          <ArrowLeft size={18} aria-hidden="true" />
        </a>
      }
      onLanguageChange={(next) => {
        if (next === locale) return;
        rememberLanguage(next === 'zh-CN' ? 'zh' : 'en');
        const url = new URL(location.href);
        url.pathname = zh
          ? url.pathname.replace('/zh/scores/', '/scores/')
          : url.pathname.replace('/scores/', '/zh/scores/');
        location.assign(url);
      }}
    />
  );
}

createRoot(document.getElementById('root')!).render(<WebsiteViewer />);
