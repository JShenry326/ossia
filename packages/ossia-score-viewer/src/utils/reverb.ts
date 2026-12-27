import { reverbPresets, type Reverb } from '../generated/protocol.ts';
import { stereoReturn } from './pianoSpace.ts';

/** Render the impulse of the WAV renderer's eight-line delay network at device rate. */
export function reverbResponse(rate: number, preset: Reverb) {
  const [, [seconds, level]] = reverbPresets.find(([id]) => id === preset)!;
  const frames = Math.ceil(rate * seconds);
  const left = new Float32Array(frames);
  const right = new Float32Array(frames);
  const delay = (n: number) => new Float32Array(Math.round((n * rate) / 44100));
  const diffusion = [113, 173, 293, 479].map(delay);
  const lines = [1153, 1289, 1429, 1559, 1669, 1823, 1999, 2137].map(delay);
  const decay = (time: number) => 0.001 ** (time / seconds);
  const feedback = lines.map((line) => decay(line.length / rate));
  const gain = level * Math.sqrt((1 - decay(1600 / 44100) ** 2) / 8);
  const filtered = new Float32Array(lines.length);
  const low = 1 - 0.988 ** (44100 / rate);
  const damping = 1 - 0.32 ** (44100 / rate);
  let bass = 0;
  for (let i = 0; i < frames; i++) {
    const input = i === 0 ? 1 : 0;
    bass += low * (input - bass);
    let send = input - bass;
    for (const line of diffusion) {
      const pos = i % line.length;
      const output = line[pos]! - 0.65 * send;
      line[pos] = send + 0.65 * output;
      send = output;
    }
    let sum = 0;
    for (let j = 0; j < 8; j++) {
      const line = lines[j]!;
      const value = filtered[j]!;
      filtered[j] = value + damping * (line[i % line.length]! - value);
      sum += filtered[j]!;
    }
    // Orthogonal feedback mixes the echoes without adding energy.
    for (let j = 0; j < 8; j++) {
      const line = lines[j]!;
      line[i % line.length] = (j < 4 ? send : -send) + feedback[j]! * (filtered[j]! - sum * 0.25);
    }
    const a = filtered[0]!,
      b = filtered[1]!,
      c = filtered[2]!,
      d = filtered[3]!;
    const e = filtered[4]!,
      f = filtered[5]!,
      g = filtered[6]!,
      h = filtered[7]!;
    left[i] = (a - b + c - d + e - f + g - h) * gain;
    right[i] = (a + b - c - d - e - f + g + h) * gain;
  }
  return [left, right] as const;
}

/** Stable send for sounding notes. Only the wet return changes when switching rooms. */
export class ReverbBus {
  readonly input: GainNode;
  private current?: { preset: Reverb; node: ConvolverNode; output: GainNode };
  private fading = new Set<GainNode>();
  private impulse?: { preset: Reverb; response: ReturnType<typeof reverbResponse> };

  private readonly master: GainNode;
  constructor(master: GainNode) {
    this.master = master;
    this.input = master.context.createGain();
  }

  set(preset?: Reverb) {
    if (this.current?.preset === preset) return;
    const context = this.master.context;
    const previous = this.current;
    if (preset && this.impulse?.preset !== preset)
      this.impulse = { preset, response: reverbResponse(context.sampleRate, preset) };
    const output = context.createGain();
    const node = preset && this.impulse && stereoReturn(context, output, this.impulse.response);
    const now = context.currentTime;
    const end = now + 0.04;
    if (previous) {
      this.input.disconnect(previous.node);
      const old = previous.output;
      const gain = old.gain.value;
      old.gain.cancelScheduledValues(now);
      old.gain.setValueAtTime(gain, now);
      old.gain.linearRampToValueAtTime(0, end);
      this.fading.add(old);
      window.setTimeout(() => {
        if (this.fading.delete(old)) old.disconnect();
      }, 100);
    }
    this.current = undefined;
    if (node && preset) {
      this.input.connect(node);
      output.connect(this.master);
      output.gain.setValueAtTime(0, now);
      output.gain.linearRampToValueAtTime(1, end);
      this.current = { preset, node, output };
    }
  }

  clear() {
    this.input.disconnect();
    this.current?.output.disconnect();
    this.current = undefined;
    for (const output of this.fading) output.disconnect();
    this.fading.clear();
  }
}
