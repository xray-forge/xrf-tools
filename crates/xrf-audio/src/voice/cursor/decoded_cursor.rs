use std::sync::Arc;

use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch, f32x4, f32x8};

use crate::decode::decoded_sound::DecodedSound;
use crate::decode::sound_channels::SoundChannels;
use crate::voice::cursor::stereo_frame::StereoFrame;

/// Position of a voice in a fully decoded sound.
#[derive(Debug)]
pub(crate) struct DecodedCursor {
  sound: Arc<DecodedSound>,
  /// Source frame the next output frame is read at, fractional when the rates differ.
  position: f64,
  is_looped: bool,
}

impl DecodedCursor {
  /// Frames of a mono sound interpolated together ([`Self::interpolate_run`]), a whole number of vectors.
  const RUN: usize = 32;

  pub(crate) fn new(sound: Arc<DecodedSound>, start_frame: u64, is_looped: bool) -> Self {
    let position: f64 = start_frame.min(sound.get_frames_count() as u64) as f64;

    Self {
      sound,
      position,
      is_looped,
    }
  }

  pub(crate) fn get_sample_rate(&self) -> u32 {
    self.sound.get_sample_rate()
  }

  pub(crate) fn get_channels(&self) -> SoundChannels {
    self.sound.get_channels()
  }

  /// Returns the source frame playing now.
  pub(crate) fn get_frame(&self) -> u64 {
    self.position as u64
  }

  /// Fills `out` with the next frames, `step` source frames apart, in the sound's own channels, with silence after its
  /// end. Returns `false` once a sound that is not looped has ended.
  pub(crate) fn render(&mut self, out: &mut [f32], step: f64) -> bool {
    let channels: usize = self.sound.get_channels().get_count();
    let frames: usize = self.sound.get_frames_count();
    let wanted: usize = out.len() / channels;
    let mut at: usize = 0;

    if frames == 0 || self.position >= frames as f64 {
      out.fill(0.0);

      return false;
    }

    while at < wanted {
      at += if step == 1.0 && self.position.fract() == 0.0 {
        self.copy(&mut out[at * channels..wanted * channels], channels)
      } else {
        self.interpolate(&mut out[at * channels..wanted * channels], channels, step)
      };

      if !self.wrap() {
        out[at * channels..].fill(0.0);

        return false;
      }
    }

    true
  }

  /// Advances `frames` output frames, `step` source frames apart, without rendering, for a silent voice. Returns
  /// `false` once a sound that is not looped has ended.
  pub(crate) fn skip(&mut self, frames: usize, step: f64) -> bool {
    if self.sound.get_frames_count() == 0 {
      return false;
    }

    self.position += frames as f64 * step;

    self.wrap()
  }

  /// Wraps a position past the end of a looped sound, and returns whether the sound plays on.
  fn wrap(&mut self) -> bool {
    let length: f64 = self.sound.get_frames_count() as f64;

    if self.position < length {
      return true;
    }

    if !self.is_looped {
      return false;
    }

    self.position %= length;

    true
  }

  /// Copies frames at the output rate up to the sound's end, and returns how many.
  fn copy(&mut self, out: &mut [f32], channels: usize) -> usize {
    let index: usize = self.position as usize;
    let count: usize = (self.sound.get_frames_count() - index).min(out.len() / channels);

    out[..count * channels].copy_from_slice(&self.sound.get_samples()[index * channels..(index + count) * channels]);
    self.position += count as f64;

    count
  }

  /// Interpolates a run of inner frames, or a single frame at the sound's edge, and returns how many. It writes at
  /// least one and none past the sound's end.
  fn interpolate(&mut self, out: &mut [f32], channels: usize, step: f64) -> usize {
    let samples: &[f32] = self.sound.get_samples();
    let frames: usize = self.sound.get_frames_count();
    let wanted: usize = out.len() / channels;
    // Bound below which a frame and its next two lie inside the sound, so `index + 2 < frames`.
    let inner_end: f64 = frames.saturating_sub(2) as f64;
    let inner: usize = if self.position >= 1.0 && self.position < inner_end {
      (((inner_end - self.position) / step) as usize).min(wanted)
    } else {
      0
    };

    if inner == 0 {
      let index: usize = self.position as usize;
      let t: f32 = (self.position - index as f64) as f32;

      StereoFrame::hermite(
        self.read_around(index, -1),
        self.read_around(index, 0),
        self.read_around(index, 1),
        self.read_around(index, 2),
        t,
      )
      .write(out, channels, 0);
      self.position += step;

      return 1;
    }

    let mut position: f64 = self.position;

    if channels == 1 {
      let (runs, rest) = out[..inner].as_chunks_mut::<{ Self::RUN }>();

      for run in runs {
        let mut windows: [[f32; 4]; Self::RUN] = [[0.0; 4]; Self::RUN];
        let mut times: [f32; Self::RUN] = [0.0; Self::RUN];

        for (window, time) in windows.iter_mut().zip(&mut times) {
          let index: usize = position as usize;

          *window = Self::read_window(samples, index);
          *time = (position - index as f64) as f32;
          position += step;
        }

        dispatch!(Level::new(), simd => Self::interpolate_run(simd, &windows, &times, run));
      }

      for slot in rest {
        let index: usize = position as usize;
        let [previous, current, next, after]: [f32; 4] = Self::read_window(samples, index);

        *slot = StereoFrame::hermite_sample(previous, current, next, after, (position - index as f64) as f32);
        position += step;
      }
    } else {
      for pair in out[..inner * 2].as_chunks_mut::<2>().0 {
        let index: usize = position as usize;
        let t: f32 = (position - index as f64) as f32;
        let window: &[f32] = &samples[(index - 1) * 2..(index + 3) * 2];

        pair[0] = StereoFrame::hermite_sample(window[0], window[2], window[4], window[6], t);
        pair[1] = StereoFrame::hermite_sample(window[1], window[3], window[5], window[7], t);
        position += step;
      }
    }

    self.position = position;

    inner
  }

  /// Returns the four mono samples of a curve from `index`: the one before it, its own and the next two.
  #[inline]
  fn read_window(samples: &[f32], index: usize) -> [f32; 4] {
    let window: &[f32] = &samples[index - 1..index + 3];

    [window[0], window[1], window[2], window[3]]
  }

  /// Interpolates a run of a mono sound, each frame on the curve through its samples in `windows` at its fraction in
  /// `times`.
  ///
  /// Eight frames are computed at once, with `load_four_interleaved` turning their windows into one vector per curve
  /// point. The caller finds the positions one at a time first, since adding them in any other way rounds differently.
  ///
  /// A resampled voice takes 0.55 of the time on an M3 Pro, with the same bits.
  #[inline(always)]
  fn interpolate_run<S: Simd>(
    simd: S,
    windows: &[[f32; 4]; Self::RUN],
    times: &[f32; Self::RUN],
    out: &mut [f32; Self::RUN],
  ) {
    for ((windows, times), out) in windows
      .as_chunks::<8>()
      .0
      .iter()
      .zip(times.as_chunks::<8>().0)
      .zip(out.as_chunks_mut::<8>().0)
    {
      let (low, high) = windows.as_flattened().split_at(16);
      let low: [f32x4<S>; 4] = f32x4::load_four_interleaved(simd, low);
      let high: [f32x4<S>; 4] = f32x4::load_four_interleaved(simd, high);
      let [previous, current, next, after]: [f32x8<S>; 4] = std::array::from_fn(|at| low[at].combine(high[at]));

      StereoFrame::hermite_sample(previous, current, next, after, f32x8::from_slice(simd, times)).store_slice(out);
    }
  }

  /// Returns the frame `offset` from `index`, wrapped for a looped sound, or silence past either end otherwise.
  fn read_around(&self, index: usize, offset: isize) -> StereoFrame {
    let frames: isize = self.sound.get_frames_count().cast_signed();
    let at: isize = index.cast_signed() + offset;
    let at: Option<isize> = if (0..frames).contains(&at) {
      Some(at)
    } else if self.is_looped {
      Some(at.rem_euclid(frames))
    } else {
      None
    };

    at.map_or(StereoFrame::SILENCE, |at| {
      StereoFrame::read(
        self.sound.get_samples(),
        self.sound.get_channels().get_count(),
        at.cast_unsigned(),
      )
    })
  }
}
