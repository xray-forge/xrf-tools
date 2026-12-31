use std::f32::consts::FRAC_PI_2;

use xrf_game_definition::DefinitionWriter;

/// Space where a strike hits, as a `StrikeReach` is written.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ImportedReach {
  /// Greatest distance to the target, in metres.
  pub(crate) distance: f32,
  /// Smallest and largest angle to the left, in radians.
  pub(crate) yaw: [f32; 2],
  /// Smallest and largest angle up, in radians.
  pub(crate) pitch: [f32; 2],
}

impl ImportedReach {
  /// Writes the distance and angles to the fields under `path`.
  ///
  /// Angles are clamped to a quarter turn, and one at that limit is left out.
  pub(crate) fn write(&self, definition: &mut DefinitionWriter, path: &str) {
    let ([min_yaw, max_yaw], [min_pitch, max_pitch]) = (self.yaw, self.pitch);

    definition.write(&format!("{path}.distance"), self.distance);

    for (field, angle, widest) in [
      ("min_yaw", min_yaw, -FRAC_PI_2),
      ("max_yaw", max_yaw, FRAC_PI_2),
      ("min_pitch", min_pitch, -FRAC_PI_2),
      ("max_pitch", max_pitch, FRAC_PI_2),
    ] {
      let angle: f32 = angle.clamp(-FRAC_PI_2, FRAC_PI_2);

      if angle != widest {
        definition.write(&format!("{path}.{field}"), angle);
      }
    }
  }
}
