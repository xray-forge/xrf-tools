use xrf_error::XrfResult;
use xrf_gltf::GltfFile;
use xrf_gltf::animation::{Interpolation, Sampler};
use xrf_gltf::json::accessor::Type;
use xrf_math::glam::{DQuat, DVec4};

/// Keys of one track, whose times are in frames of the clip.
pub(crate) struct KeyCurve {
  /// Frame of each key, ascending. It has a fraction for a key between two frames.
  frames: Vec<f64>,
  /// Value of each key, or its tangent in, value and tangent out. A vector's last number is zero.
  values: Vec<DVec4>,
  interpolation: Interpolation,
  /// Whether the values are quaternions.
  is_rotation: bool,
  /// Frames a second.
  rate: f64,
}

impl KeyCurve {
  /// Largest distance of a key from the frame it is taken to be on, in frames. A time is seldom an exact number.
  pub(crate) const FRAME_TOLERANCE: f64 = 0.01;

  /// Reads the keys of `sampler`, which has as many values as times.
  ///
  /// # Errors
  ///
  /// Returns an error when an array does not read.
  pub(crate) fn read(file: &GltfFile, sampler: &Sampler<'_>, rate: f32) -> XrfResult<Self> {
    let rate: f64 = rate.into();
    let is_rotation: bool = sampler.output().dimensions() == Type::Vec4;
    let numbers: Vec<f32> = file.read_numbers(&sampler.output())?;

    Ok(Self {
      frames: file
        .read_numbers(&sampler.input())?
        .into_iter()
        .map(|it| Self::find_frame(it, rate))
        .collect(),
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

    if (frame - whole).abs() <= Self::FRAME_TOLERANCE {
      whole
    } else {
      frame
    }
  }

  /// Returns the value at each of the first `count` frames, or the one value that all of them have. The first key holds
  /// before it, and the last after it.
  pub(crate) fn sample(&self, count: u32) -> Vec<DVec4> {
    let mut values: Vec<DVec4> = (0..count).map(|it| self.sample_frame(it.into())).collect();

    if values.windows(2).all(|it| it[0] == it[1]) {
      values.truncate(1);
    }

    values
  }

  fn sample_frame(&self, frame: f64) -> DVec4 {
    let next: usize = self.frames.partition_point(|it| *it <= frame);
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
