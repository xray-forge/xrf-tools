use std::f32::consts::FRAC_PI_2;

use xrf_game_definition::DefinitionWriter;

/// One way a monster strikes, a row of the section its `attack_params` names (`SAAParam`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct AttackRow {
  power: f32,
  impulse: f32,
  direction: [f32; 3],
  /// The least and the most angle to its left.
  yaw: [f32; 2],
  /// The least and the most angle up.
  pitch: [f32; 2],
  distance: f32,
}

impl AttackRow {
  /// Reads `text`: when in its motion it lands, which nothing reads, its power, its impulse and that's direction, the
  /// angles it reaches and how far. `None` for anything but eleven numbers.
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

  /// Writes what it does to its target to the fields under `path`.
  pub(crate) fn write_hit(&self, attack: &mut DefinitionWriter, path: &str) {
    let [x, y, z] = self.direction;

    attack.write(&format!("{path}.power"), self.power);
    attack.write(&format!("{path}.impulse"), self.impulse);
    attack.write(&format!("{path}.direction"), format_args!("{x}, {y}, {z}"));
  }

  /// Writes where it finds its target to the fields under `path`, an angle of a quarter turn or more left
  /// out.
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
