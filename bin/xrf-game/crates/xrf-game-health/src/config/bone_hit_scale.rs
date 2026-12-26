use serde::Serialize;

/// How a hit on one bone counts, `CBoneInstance`'s parameters as `CDamageManager` sets them: the factor on the health
/// it takes and the factor on the wound it leaves.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BoneHitScale {
  pub hit: f32,
  pub wound: f32,
}

impl Default for BoneHitScale {
  /// Counting a hit whole.
  fn default() -> Self {
    Self { hit: 1.0, wound: 1.0 }
  }
}

impl BoneHitScale {
  /// Reads a `damage` line, `hit_scale, fx_index, wound_scale[, aim_scale]`, each number as `atof` reads it, so a
  /// missing one is 0.
  pub fn parse(value: &str) -> Self {
    let numbers: Vec<f32> = value
      .split(',')
      .map(|item| item.trim().parse::<f32>().unwrap_or(0.0))
      .collect();

    Self {
      hit: numbers.first().copied().unwrap_or(0.0),
      wound: numbers.get(2).copied().unwrap_or(0.0),
    }
  }
}
