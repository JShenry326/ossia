import { useState } from 'react';

import { reverbPresets, type Reverb } from '../generated/protocol.ts';

export interface PublishedReverb {
  value: Reverb | undefined;
  set: (preset: Reverb | undefined) => void;
}

/** The player remounts per edition, but the listener's choice follows the score. */
export function usePublishedReverb(documentId: string): PublishedReverb {
  const key = 'ossia:reverb:' + documentId;
  const [value, setValue] = useState<Reverb | undefined>(() => {
    try {
      const stored = localStorage.getItem(key);
      if (stored === 'off') return undefined;
      return reverbPresets.find(([id]) => id === stored)?.[0] ?? 'recitalHall';
    } catch {
      return 'recitalHall';
    }
  });

  function set(preset: Reverb | undefined) {
    setValue(preset);
    try {
      localStorage.setItem(key, preset ?? 'off');
    } catch {
      // Keep playback adjustable when the browser blocks local storage.
    }
  }
  return { value, set };
}
