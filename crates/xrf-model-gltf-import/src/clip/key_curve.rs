use xrf_error::XrfResult;
use xrf_gltf::animation::{Interpolation, Sampler};
use xrf_gltf::json::accessor::Type;
use xrf_gltf::{Accessor, GltfFile};
use xrf_math::glam::{DQuat, DVec4};

use crate::clip::gltf_clip_import::GltfClipImport;

/// Keys of one track, whose times are in frames of the clip.
pub(crate) struct KeyCurve<'a> {
  /// Frame of each key, ascending. It has a fraction for a key between two frames.
  frames: &'a [f64],
  /// Value of each key, or its tangent in, value and tangent out. A vector's last number is zero.
  values: Vec<DVec4>,
  interpolation: Interpolation,
  /// Whether the values are quaternions.
  is_rotation: bool,
  /// Frames a second.
  rate: f64,
}

impl<'a> KeyCurve<'a> {
  /// Reads the frame of each of the keys at `times`, at `rate` frames a second.
  ///
  /// # Errors
  ///
  /// Returns an error when the array does not read.
  pub(crate) fn read_frames(file: &GltfFile, times: &Accessor<'_>, rate: f64) -> XrfResult<Vec<f64>> {
    Ok(
      file
        .read_numbers(times)?
        .into_iter()
        .map(|it| Self::find_frame(it, rate))
        .collect(),
    )
  }

  /// Reads the keys of `sampler`, which are at `frames` and have as many values as these.
  ///
  /// # Errors
  ///
  /// Returns an error when the array does not read.
  pub(crate) fn read(file: &GltfFile, sampler: &Sampler<'_>, frames: &'a [f64], rate: f64) -> XrfResult<Self> {
    let is_rotation: bool = sampler.output().dimensions() == Type::Vec4;
    let numbers: Vec<f32> = file.read_numbers(&sampler.output())?;

    Ok(Self {
      frames,
      values: numbers
        .chunks_exact(sampler.output().dimensions().multiplicity())
        .map(|it| {
          DVec4::from_array(std::array::from_fn(|axis| {
            it.get(axis).copied().unwrap_or_default().into()
          }))
        })
        .collect(),
      interpolation: sampler.interpolation(),
      is_rotation,
      rate,
    })
  }

  /// Returns the frame of a time in seconds: a whole one when the time is as good as on it.
  pub(crate) fn find_frame(time: f32, rate: f64) -> f64 {
    let frame: f64 = f64::from(time) * rate;
    let whole: f64 = frame.round();

    if (frame - whole).abs() <= GltfClipImport::FRAME_TOLERANCE {
      whole
    } else {
      frame
    }
  }

  /// Returns the value at each of the first `count` frames, or the one value that all of them have. The first key holds
  /// before it, and the last after it.
  pub(crate) fn sample(&self, count: u32) -> Vec<DVec4> {
    let mut next: usize = 0;
    let mut values: Vec<DVec4> = (0..count)
      .map(|frame| {
        let frame: f64 = frame.into();

        while self.frames.get(next).is_some_and(|it| *it <= frame) {
          next += 1;
        }

        self.sample_frame(frame, next)
      })
      .collect();

    if values.windows(2).all(|it| it[0] == it[1]) {
      values.truncate(1);
    }

    values
  }

  /// Returns the value at `frame`, where `next` is the first key after it.
  fn sample_frame(&self, frame: f64, next: usize) -> DVec4 {
    let last: usize = next.saturating_sub(1);

    if next == 0 || next == self.frames.len() || self.frames[last] == frame || self.interpolation == Interpolation::Step
    {
      return self.get_value(last);
    }

    let span: f64 = self.frames[next] - self.frames[last];
    let share: f64 = (frame - self.frames[last]) / span;
    let (from, to): (DVec4, DVec4) = (self.get_value(last), self.get_value(next));

    if self.interpolation == Interpolation::CubicSpline {
      let seconds: f64 = span / self.rate;
      let (square, cube): (f64, f64) = (share * share, share * share * share);

      return from * (2.0 * cube - 3.0 * square + 1.0)
        + self.values[last * 3 + 2] * seconds * (cube - 2.0 * square + share)
        + to * (3.0 * square - 2.0 * cube)
        + self.values[next * 3] * seconds * (cube - square);
    }

    if from == to {
      from
    } else if self.is_rotation {
      // It takes the shorter way round, as the format asks. Numbers stored short are not quite of unit length.
      DQuat::from_vec4(from.normalize())
        .slerp(DQuat::from_vec4(to.normalize()), share)
        .into()
    } else {
      from.lerp(to, share)
    }
  }

  fn get_value(&self, key: usize) -> DVec4 {
    match self.interpolation {
      Interpolation::CubicSpline => self.values[key * 3 + 1],
      Interpolation::Linear | Interpolation::Step => self.values[key],
    }
  }
}
