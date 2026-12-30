use std::f32::consts::FRAC_PI_2;

use xrf_game_definition::DefinitionWriter;

use crate::damage::hit_type::HitType;

/// Strike of a monster, a row of its `attack_params` section (`SAAParam`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct AttackRow {
  power: f32,
  impulse: f32,
  direction: [f32; 3],
  /// Smallest and largest angle to the left, in radians.
  yaw: [f32; 2],
  /// Smallest and largest angle up, in radians.
  pitch: [f32; 2],
  distance: f32,
}

impl AttackRow {
  /// Parses eleven numbers, or returns `None` for anything else.
  ///
  /// They are the time of the hit within its motion, which is dropped, the power, the impulse, the impulse's direction
  /// (3), the yaw range (2), the pitch range (2) and the distance.
  pub(crate) fn parse(text: &str) -> Option<Self> {
    let numbers: Vec<f32> = text
      .split(',')
      .map(|number| number.trim().parse().ok())
      .collect::<Option<_>>()?;
    let [
      _,
      power,
      impulse,
      x,
      y,
      z,
      min_yaw,
      max_yaw,
      min_pitch,
      max_pitch,
      distance,
    ] = <[f32; 11]>::try_from(numbers).ok()?;

    Some(Self {
      power,
      impulse,
      direction: [x, y, z],
      yaw: [min_yaw, max_yaw],
      pitch: [min_pitch, max_pitch],
      distance,
    })
  }

  /// Writes the hit on the target to the fields under `path`.
  pub(crate) fn write_hit(&self, attack: &mut DefinitionWriter, path: &str) {
    let [x, y, z] = self.direction;

    attack.write(&format!("{path}.damage_type"), HitType::WOUND.damage_type);
    attack.write(&format!("{path}.power"), self.power);
    attack.write(&format!("{path}.impulse"), self.impulse);
    attack.write(&format!("{path}.direction"), format_args!("{x}, {y}, {z}"));
  }

  /// Writes the distance and angles of the reach to the fields under `path`.
  ///
  /// Angles are clamped to a quarter turn, and one at that limit is left out.
  pub(crate) fn write_reach(&self, attack: &mut DefinitionWriter, path: &str) {
    let ([min_yaw, max_yaw], [min_pitch, max_pitch]) = (self.yaw, self.pitch);

    attack.write(&format!("{path}.distance"), self.distance);

    for (field, angle, widest) in [
      ("min_yaw", min_yaw, -FRAC_PI_2),
      ("max_yaw", max_yaw, FRAC_PI_2),
      ("min_pitch", min_pitch, -FRAC_PI_2),
      ("max_pitch", max_pitch, FRAC_PI_2),
    ] {
      let angle: f32 = angle.clamp(-FRAC_PI_2, FRAC_PI_2);

      if angle != widest {
        attack.write(&format!("{path}.{field}"), angle);
      }
    }
  }
}
