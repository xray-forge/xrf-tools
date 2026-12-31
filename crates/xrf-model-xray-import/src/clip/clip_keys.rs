use xray_skeleton::SkeletonMotionPayload;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::{Accessor, Index};
use xrf_math::glam::{Quat, Vec3};
use xrf_math::{Quaternion, Vector3d};

use crate::model_space::ModelSpace;

/// Keys of the clips of one document. Clips of one length share their times, and bones that are held alike share a key.
#[derive(Default)]
pub(crate) struct ClipKeys {
  /// Times by the number of keys.
  times: HashMap<usize, Index<Accessor>>,
  /// Times of the first and the last of so many keys.
  ends: HashMap<usize, Index<Accessor>>,
  rotations: HashMap<[i16; 4], Index<Accessor>>,
  /// Translations by their bits.
  translations: HashMap<[u32; 3], Index<Accessor>>,
}

impl ClipKeys {
  /// Largest difference from one that the length of a rotation key may have.
  const LENGTH_TOLERANCE: f32 = 1e-3;

  /// Adds the times of `count` keys, one a frame from the start.
  pub(crate) fn push_times(&mut self, builder: &mut GltfBuilder, count: usize) -> Index<Accessor> {
    *self.times.entry(count).or_insert_with(|| {
      let times: Vec<f32> = (0..count).map(Self::get_time).collect();

      builder.push_key_times(&times)
    })
  }

  /// Adds the times of the first and the last of `count` keys, which are at least two.
  pub(crate) fn push_ends(&mut self, builder: &mut GltfBuilder, count: usize) -> Index<Accessor> {
    *self
      .ends
      .entry(count)
      .or_insert_with(|| builder.push_key_times(&[0.0, Self::get_time(count - 1)]))
  }

  /// Adds rotation keys in the 16 bits X-Ray stores them in, each turned the short way from the one before.
  ///
  /// # Errors
  ///
  /// Returns an error when a key is no rotation.
  pub(crate) fn push_rotations(
    &mut self,
    builder: &mut GltfBuilder,
    rotations: &[Quaternion],
  ) -> XrfResult<Index<Accessor>> {
    let mut keys: Vec<[i16; 4]> = Vec::with_capacity(rotations.len());
    let mut before: Option<Quat> = None;

    for (frame, rotation) in rotations.iter().enumerate() {
      let rotation: Quat = ModelSpace::mirror_rotation(*rotation);

      if !(1.0 - Self::LENGTH_TOLERANCE..=1.0 + Self::LENGTH_TOLERANCE).contains(&rotation.length()) {
        return Err(XrfError::invalid(format!("key {frame} is no rotation")));
      }

      let rotation: Quat = match before {
        Some(before) if before.dot(rotation) < 0.0 => -rotation,
        _ => rotation,
      };

      before = Some(rotation);
      keys.push(rotation.to_array().map(|it| (it * f32::from(i16::MAX)).round() as i16));
    }

    Ok(match keys[..] {
      [held] => *self
        .rotations
        .entry(held)
        .or_insert_with(|| builder.push_key_rotations(&keys)),
      _ => builder.push_key_rotations(&keys),
    })
  }

  /// Adds translation keys, or returns `None` when one of them is not a number.
  pub(crate) fn push_translations(
    &mut self,
    builder: &mut GltfBuilder,
    translations: &[Vector3d],
  ) -> Option<Index<Accessor>> {
    let keys: Vec<Vec3> = translations.iter().copied().map(ModelSpace::mirror_vector).collect();

    if !keys.iter().all(|it| it.is_finite()) {
      return None;
    }

    let keys: Vec<[f32; 3]> = keys.iter().map(Vec3::to_array).collect();

    Some(match keys[..] {
      [held] => *self
        .translations
        .entry(held.map(f32::to_bits))
        .or_insert_with(|| builder.push_key_translations(&keys)),
      _ => builder.push_key_translations(&keys),
    })
  }

  /// Returns the time of a frame. One that is no exact float is the next float above, since an editor that cuts times
  /// to whole frames would lose the last frame to the one below.
  fn get_time(frame: usize) -> f32 {
    let rate: f64 = f64::from(SkeletonMotionPayload::SAMPLE_FPS);
    let time: f32 = (frame as f64 / rate) as f32;

    if f64::from(time) * rate < frame as f64 {
      time.next_up()
    } else {
      time
    }
  }
}
