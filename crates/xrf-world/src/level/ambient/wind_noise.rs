use std::time::Duration;

use crate::random_generator::RandomGenerator;

/// Number of gradients in the table (`PERLIN_SAMPLE_SIZE`), a power of two so an index wraps by a mask.
const SAMPLES: usize = 256;

/// Offset added to the argument before it is split into a table cell and a fraction (`N`).
const LIFT: f32 = 4096.0;

/// Period of the noise in its argument.
///
/// The cell is masked by `SAMPLES - 1`, so a step of `SAMPLES` changes neither cell nor fraction while the argument
/// plus `LIFT` stays positive.
const PERIOD: f32 = SAMPLES as f32;

/// `SetOctaves(2)` and `SetAmplitude(0.66666f)`, as `CEnvironment` sets its noise up.
const OCTAVES: usize = 2;
const AMPLITUDE: f32 = 0.66666;

/// `CPerlinNoise1D`, the noise behind `wind_strength_factor` in `CEnvironment`: two octaves of one-dimensional gradient
/// noise.
///
/// Each read advances the octaves by the time since the last one at the current frequency, so a change of frequency
/// causes no jump. The tables come from a seed rather than the C library's `rand`, so the values differ from the
/// engine's.
pub(crate) struct WindNoise {
  /// Shuffled order of the cells (`p`) and their gradients (`g1`), each repeated past the end as in the engine.
  order: [usize; SAMPLES * 2 + 2],
  gradients: [f32; SAMPLES * 2 + 2],
  /// Time of each octave (`mTimes`), and the time of the last read (`mPrevContiniousTime`).
  times: [f32; OCTAVES],
  previous: Duration,
}

impl WindNoise {
  /// Creates the noise with random gradients in `[-1, 1)` in a shuffled order, as `init` does.
  pub(crate) fn new(seed: u64) -> Self {
    let mut random: RandomGenerator = RandomGenerator::new(seed);
    let mut order: [usize; SAMPLES * 2 + 2] = [0; SAMPLES * 2 + 2];
    let mut gradients: [f32; SAMPLES * 2 + 2] = [0.0; SAMPLES * 2 + 2];

    for index in 0..SAMPLES {
      order[index] = index;
      gradients[index] = random.between(-1.0, 1.0);
    }

    for index in (1..SAMPLES).rev() {
      let other: usize = ((random.next_fraction() * SAMPLES as f32) as usize).min(SAMPLES - 1);

      order.swap(index, other);
    }

    for index in 0..SAMPLES + 2 {
      order[SAMPLES + index] = order[index];
      gradients[SAMPLES + index] = gradients[index];
    }

    Self {
      order,
      gradients,
      times: [0.0; OCTAVES],
      previous: Duration::ZERO,
    }
  }

  /// Returns the noise at `time` for the given frequency, between -2/3 and 2/3, as `GetContinious` does.
  ///
  /// Each octave's time is kept within one `PERIOD`, so the noise stays precise however long the clock runs.
  pub(crate) fn read(&mut self, time: Duration, frequency: f32) -> f32 {
    let mut step: f32 = time.saturating_sub(self.previous).as_secs_f32();
    let mut amplitude: f32 = AMPLITUDE;
    let mut result: f32 = 0.0;

    self.previous = time;
    step *= frequency;

    for octave in &mut self.times {
      *octave = (*octave + step).rem_euclid(PERIOD);
      result += Self::noise(&self.order, &self.gradients, *octave) * amplitude;
      step *= 2.0;
      amplitude *= 0.5;
    }

    result
  }

  /// Returns the eased blend between the gradients of the two cells around `argument`, as `noise` does.
  fn noise(order: &[usize], gradients: &[f32], argument: f32) -> f32 {
    let lifted: f32 = argument + LIFT;
    let first: usize = (lifted as i64 as usize) & (SAMPLES - 1);
    let second: usize = (first + 1) & (SAMPLES - 1);
    let into: f32 = lifted - lifted.trunc();
    let eased: f32 = into * into * (3.0 - 2.0 * into);
    let u: f32 = into * gradients[order[first]];
    let v: f32 = (into - 1.0) * gradients[order[second]];

    u + eased * (v - u)
  }
}
