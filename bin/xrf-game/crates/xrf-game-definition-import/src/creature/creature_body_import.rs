use xrf_game_collision::CreatureBodyDefinition;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_ltx::Section;

use crate::creature::creature_sections::CreatureSections;
use crate::import::config_vector::ConfigVector;

/// The body a creature section stands in, as `CPHSimpleCharacter::Create` makes a capsule of its first box.
pub(crate) struct CreatureBodyImport;

impl CreatureBodyImport {
  /// The mass of one naming none, the actor's.
  const DEFAULT_MASS: f32 = 94.0;

  /// Reads the body of creature section `name`; `None` for one whose first box is missing or of no size.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str, section: &Section) -> Option<WrittenDefinition> {
    let [x, center_height, z] = ConfigVector::read(section, "ph_box0_center")?.get();
    let [half_width, half_height, half_depth] = ConfigVector::read(section, "ph_box0_size")?.get();
    let radius: f32 = half_width.min(half_depth);
    let mut mass: f32 = section.get_f32("ph_mass").unwrap_or(Self::DEFAULT_MASS);
    let mut body: DefinitionWriter = DefinitionWriter::new::<CreatureBodyDefinition>();

    if radius <= 0.0 || half_height <= 0.0 {
      sections.note(name, "ph_box0_size", "is of no size, so others walk through it");

      return None;
    }

    if x != 0.0 || z != 0.0 {
      sections.note(name, "ph_box0_center", "stands beside its feet, so it is put over them");
    }

    if mass <= 0.0 {
      sections.note(
        name,
        "ph_mass",
        &format!("is no mass, so it is written as {}", Self::DEFAULT_MASS),
      );
      mass = Self::DEFAULT_MASS;
    }

    // A box lower than it is wide gives a ball.
    let height: f32 = 2.0 * half_height.max(radius);

    body.write("height", height);
    body.write("radius", radius);

    // One standing on its feet says no more.
    if center_height != height / 2.0 {
      body.write("center_height", center_height);
    }

    body.write("mass", mass);

    for (field, key, default) in [
      ("knockdown_speed", "knockdown_speed", 0.8),
      ("killing_impulse_factor", "ph_skel_fatal_impulse_factor", 6.0),
    ] {
      body.write(field, section.get_f32(key).unwrap_or(default));
    }

    Some(body.finish())
  }
}
