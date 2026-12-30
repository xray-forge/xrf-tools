use xrf_math::{Quaternion, Vector3d};

/// Local transform of one bone in a motion, X-Ray's `CKey`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BoneKey {
  pub(crate) rotation: Quaternion,
  pub(crate) translation: Vector3d,
  /// Scale along the bone's own axes, which X-Ray's keys do not have.
  pub(crate) scale: Vector3d,
}

impl BoneKey {
  /// Key that leaves a bone at its parent's transform.
  pub(crate) const IDENTITY: Self = Self {
    rotation: Quaternion {
      x: 0.0,
      y: 0.0,
      z: 0.0,
      w: 1.0,
    },
    translation: Vector3d::ZERO,
    scale: Vector3d::ONE,
  };

  /// Distance of two rotations' cosine from one below which slerp becomes a linear blend, `EPS`.
  const SLERP_EPSILON: f32 = 0.00001;

  /// Interpolates from `self` to `other` by `share`, in `[0, 1]` (`KEY_Interp`).
  ///
  /// The rotation is slerped along the shorter arc and left unnormalised, as `_quaternion::slerp` does; the translation
  /// and the scale are lerped.
  pub(crate) fn interpolate(&self, other: &Self, share: f32) -> Self {
    let (from, to) = (&self.rotation, &other.rotation);
    let cosine: f32 = from.w * to.w + from.x * to.x + from.y * to.y + from.z * to.z;
    let (cosine, sign) = if cosine < 0.0 { (-cosine, -1.0) } else { (cosine, 1.0) };
    let (from_scale, to_scale) = if 1.0 - cosine > Self::SLERP_EPSILON {
      let omega: f32 = cosine.acos();
      let inverse_sine: f32 = 1.0 / omega.sin();

      (
        (omega - share * omega).sin() * inverse_sine,
        (share * omega).sin() * inverse_sine,
      )
    } else {
      (1.0 - share, share)
    };
    let to_scale: f32 = to_scale * sign;

    Self {
      rotation: Quaternion {
        x: from_scale * from.x + to_scale * to.x,
        y: from_scale * from.y + to_scale * to.y,
        z: from_scale * from.z + to_scale * to.z,
        w: from_scale * from.w + to_scale * to.w,
      },
      translation: Self::lerp(&self.translation, &other.translation, share),
      scale: Self::lerp(&self.scale, &other.scale, share),
    }
  }

  fn lerp(start: &Vector3d, end: &Vector3d, share: f32) -> Vector3d {
    Vector3d::new(
      start.x + (end.x - start.x) * share,
      start.y + (end.y - start.y) * share,
      start.z + (end.z - start.z) * share,
    )
  }

  /// Mixes keys by weight, heaviest first, each next key by its share of the weight so far (`MixInterlerp`); `None` for
  /// no keys.
  pub(crate) fn mix(keys: &mut [(Self, f32)]) -> Option<Self> {
    keys.sort_by(|left, right| right.1.total_cmp(&left.1));

    let ((first, weight), rest) = keys.split_first()?;
    let mut total: f32 = *weight;

    Some(rest.iter().fold(*first, |mixed, (key, weight)| {
      total += weight;

      let share: f32 = if total.abs() <= f32::EPSILON {
        0.0
      } else {
        (weight / total).clamp(0.0, 1.0)
      };

      mixed.interpolate(key, share)
    }))
  }
}
