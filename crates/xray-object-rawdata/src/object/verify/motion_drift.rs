use xray_skeleton::{SkeletonBoneMotion, SkeletonMotionPayload};
use xrf_error::XrfResult;
use xrf_math::Quaternion;

/// Largest difference between the keys of two motions, over every bone and frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct MotionDrift {
  /// Rotation in degrees.
  pub(crate) rotation: f64,
  /// Translation in metres.
  pub(crate) translation: f32,
}

impl MotionDrift {
  /// Drift within which keys pose a bone alike: a few steps of a 16-bit rotation, and a tenth of a millimetre.
  const ROTATION_TOLERANCE: f64 = 0.01;
  const TRANSLATION_TOLERANCE: f32 = 1e-4;

  /// Measures the drift of `motion` from `other` over their frames, each posing the same `bones` in one order.
  ///
  /// # Errors
  ///
  /// Returns an error when the keys of either do not decode for that many bones.
  pub(crate) fn between(
    motion: &SkeletonMotionPayload,
    other: &SkeletonMotionPayload,
    bones: usize,
  ) -> XrfResult<Self> {
    let runs: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(bones)?;
    let others: Vec<SkeletonBoneMotion> = other.decode_bone_motions(bones)?;
    let mut drift: Self = Self::default();

    for (run, other_run) in runs.iter().zip(&others) {
      for frame in 0..other.count as usize {
        drift.rotation = drift.rotation.max(Self::get_angle(
          &run.get_rotation(frame),
          &other_run.get_rotation(frame),
        ));
        drift.translation = drift
          .translation
          .max(run.get_translation(frame).distance(other_run.get_translation(frame)));
      }
    }

    Ok(drift)
  }

  /// Returns whether the drift is within tolerance, so both motions pose every bone alike.
  pub(crate) fn is_none(&self) -> bool {
    self.rotation <= Self::ROTATION_TOLERANCE && self.translation <= Self::TRANSLATION_TOLERANCE
  }

  /// Returns the angle between two rotations, in degrees.
  ///
  /// A quantised rotation is not of unit length, and a quaternion and its negation turn alike.
  fn get_angle(first: &Quaternion, second: &Quaternion) -> f64 {
    let components = |it: &Quaternion| [it.x, it.y, it.z, it.w].map(f64::from);
    let dot = |a: [f64; 4], b: [f64; 4]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    let (first, second): ([f64; 4], [f64; 4]) = (components(first), components(second));
    let cosine: f64 = dot(first, second).abs() / (dot(first, first) * dot(second, second)).sqrt();

    // Two keys of no rotation pose nothing.
    if cosine.is_nan() {
      return 0.0;
    }

    (2.0 * cosine.min(1.0).acos()).to_degrees()
  }
}
