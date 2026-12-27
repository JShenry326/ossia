//! Late stereo return. The browser convolves with the same network's impulse
//! response (viewer/utils/reverb.ts). WAV streams it with bounded memory.
use super::OUTPUT_RATE;
use ossia_types::Reverb;

struct Delay {
    samples: Vec<f32>,
    cursor: usize,
}

impl Delay {
    fn new(frames: usize) -> Self {
        Self {
            samples: vec![0.; frames],
            cursor: 0,
        }
    }

    fn write(&mut self, value: f32) {
        self.samples[self.cursor] = value;
        self.cursor += 1;
        if self.cursor == self.samples.len() {
            self.cursor = 0;
        }
    }

    fn diffuse(&mut self, input: f32) -> f32 {
        let output = self.samples[self.cursor] - 0.65 * input;
        self.write(input + 0.65 * output);
        output
    }
}

pub(super) struct Return {
    diffusion: [Delay; 4],
    lines: [Delay; 8],
    feedback: [f32; 8],
    filtered: [f32; 8],
    bass: f32,
    level: f32,
}

impl Return {
    pub(super) fn new(preset: Reverb) -> Self {
        let (seconds, level) = preset.parameters();
        let lengths = [1153, 1289, 1429, 1559, 1669, 1823, 1999, 2137];
        let decay =
            |frames: usize| 0.001_f64.powf(frames as f64 / (f64::from(OUTPUT_RATE) * seconds));
        // Compensate for the energy accumulated by longer decays.
        Self {
            diffusion: [113, 173, 293, 479].map(Delay::new),
            lines: lengths.map(Delay::new),
            feedback: lengths.map(|n| decay(n) as f32),
            filtered: [0.; 8],
            bass: 0.,
            level: (level * (1. - decay(1600).powi(2)).sqrt() / 8_f64.sqrt()) as f32,
        }
    }

    pub(super) fn next(&mut self, input: f32) -> [f32; 2] {
        // Limit bass buildup, then scatter transients before the first echoes.
        self.bass += 0.012 * (input - self.bass);
        let mut send = input - self.bass;
        for delay in &mut self.diffusion {
            send = delay.diffuse(send);
        }
        let mut sum = 0.;
        for (line, value) in self.lines.iter().zip(&mut self.filtered) {
            *value += 0.68 * (line.samples[line.cursor] - *value);
            sum += *value;
        }
        // Householder reflection preserves energy before per-path attenuation.
        for (i, line) in self.lines.iter_mut().enumerate() {
            let excitation = if i < 4 { send } else { -send };
            line.write(excitation + self.feedback[i] * (self.filtered[i] - sum * 0.25));
        }
        let [a, b, c, d, e, f, g, h] = self.filtered;
        [
            (a - b + c - d + e - f + g - h) * self.level,
            (a + b - c - d - e - f + g + h) * self.level,
        ]
    }
}
