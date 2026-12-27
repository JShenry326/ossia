import { expect, test } from 'vite-plus/test';

import { reverbPresets } from '../../src/generated/protocol.ts';
import { reverbResponse } from '../../src/utils/reverb.ts';

test.each([44100, 48000, 96000])(
  'reverb preserves the attack and decays in stereo at %i Hz',
  (rate) => {
    let previousEnergy = 0;
    for (const [preset, [seconds]] of reverbPresets) {
      const [left, right] = reverbResponse(rate, preset);
      expect(left.length).toBe(Math.ceil(seconds * rate));
      expect(left.findIndex((v) => v !== 0)).toBe(Math.round((1153 * rate) / 44100));
      let cross = 0;
      for (let i = 0; i < left.length; i++) cross += left[i]! * right[i]!;
      const energy = (x: Float32Array) => x.reduce((sum, v) => sum + v * v, 0);
      const stereoEnergy = energy(left) + energy(right);
      expect(stereoEnergy).toBeGreaterThan(previousEnergy);
      previousEnergy = stereoEnergy;
      expect(Math.abs(cross) / Math.sqrt(energy(left) * energy(right))).toBeLessThan(0.6);
      for (const side of [left, right]) {
        const total = energy(side);
        expect(total).toBeGreaterThan(0.001);
        expect(total).toBeLessThan(0.12);
        expect(energy(side.subarray(Math.floor(0.9 * side.length)))).toBeLessThan(total * 0.0001);
      }
    }
  },
);
