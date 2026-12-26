/// How a hit on a bone counts, as a line of a `damage` section says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BoneScale {
  pub(crate) hit: f32,
  pub(crate) wound: f32,
}

impl BoneScale {
  /// A hit counting whole, as on a bone no line speaks of.
  pub(crate) const WHOLE: Self = Self { hit: 1.0, wound: 1.0 };

  /// Reads `hit_scale, fx_index, wound_scale[, aim_scale]` as `atof` does, a missing or unreadable number 0.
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
