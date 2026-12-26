/// Scales of a hit on a bone, from a line of a `damage` section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BoneScale {
  pub(crate) hit: f32,
  pub(crate) wound: f32,
}

impl BoneScale {
  /// Unscaled hit, as on a bone without a line.
  pub(crate) const WHOLE: Self = Self { hit: 1.0, wound: 1.0 };

  /// Parses `hit_scale, fx_index, wound_scale[, aim_scale]`. A missing or unreadable number is 0, as with `atof`.
  pub(crate) fn parse(line: &str) -> Self {
    let read = |index: usize| -> f32 {
      line
        .split(',')
        .nth(index)
        .and_then(|number| number.trim().parse().ok())
        .unwrap_or_default()
    };

    Self {
      hit: read(0),
      wound: read(2),
    }
  }
}
