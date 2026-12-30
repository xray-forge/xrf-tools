use xrf_game_collision::CreatureBodyDefinition;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};

use crate::creature::creature_sections::CreatureSections;
use crate::damage::hit_type::HitType;
use crate::import::config_section::ConfigSection;
use crate::import::config_vector::ConfigVector;

/// Import of a creature's body, a capsule made from its first box as in `CPHSimpleCharacter::Create`.
pub(crate) struct CreatureBodyImport;

impl CreatureBodyImport {
  /// Mass used when a section gives none, the actor's, in kilograms.
  const DEFAULT_MASS: f32 = 94.0;

  /// Reads the body of creature section `name`, or returns `None` when its first box is missing or has no size.
  pub(crate) fn read(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
  ) -> Option<WrittenDefinition> {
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

    // A capsule standing on its feet is the default.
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

    // `CActor::UpdateCL`.
    body.write("crash_damage_type", HitType::STRIKE.damage_type);
    body.write("injurious_crash_damage_type", HitType::RADIATION.damage_type);

    Some(body.finish())
  }
}
