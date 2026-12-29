import type { ExportFormat } from './ExportParts.tsx';

/** Per-score settings. Passwords and other per-export choices stay in the dialog. */
export interface ExportSettings {
  packageOptions: { includeAnnotations: boolean; includeHistory: boolean; includeDrawing: boolean };
  format: ExportFormat;
  fileName: string | null;
  includeDrawing: boolean;
  width: number;
  pngQuality: number;
  pngTransparent: boolean;
  pageRangeEnabled: boolean;
  pageStart: number;
  pageEnd: number;
  expandRepeats: boolean;
  measureRangeEnabled: boolean;
  measureStart: number;
  measureEnd: number;
}

export const defaultExportSettings: ExportSettings = {
  format: 'ossia',
  packageOptions: { includeAnnotations: false, includeDrawing: false, includeHistory: false },
  fileName: null,
  includeDrawing: true,
  width: 1600,
  pngQuality: 90,
  pngTransparent: false,
  pageRangeEnabled: false,
  pageStart: 1,
  pageEnd: 1,
  expandRepeats: true,
  measureRangeEnabled: false,
  measureStart: 1,
  measureEnd: 1,
};
