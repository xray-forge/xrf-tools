use xray_spawn::AlifeClass;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_weapons::AmmoDefinition;

use crate::damage::hit_type::HitType;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_section::ConfigSection;
use crate::import::definition_text::DefinitionText;
use crate::import::object_sections::ObjectSections;
use crate::weapon::launched_projectiles::LaunchedProjectiles;

/// Import of a tree's ammo sections, read as `CCartridge::Load` does.
pub(crate) struct AmmoImport;

impl AmmoImport {
  /// File for ammo, under a tree's `definitions`.
  const PATH: &'static str = "weapons/ammo.ltx";

  /// Field of each factor of a round and the key it is read from.
  const FACTORS: [(&'static str, &'static str); 2] = [
    ("camera_dispersion_factor", "k_cam_dispersion"),
    ("wear_factor", "impair"),
  ];

  /// Field of each factor of a round's bullets and the key it is read from.
  const BULLET_FACTORS: [(&'static str, &'static str); 5] = [
    ("distance_factor", "k_dist"),
    ("dispersion_factor", "k_disp"),
    ("hit_factor", "k_hit"),
    ("impulse_factor", "k_impulse"),
    ("speed_factor", "k_bullet_speed"),
  ];

  /// Other keys of a round's bullets.
  const PIERCING_KEY: &'static str = "k_ap";
  const PELLETS_KEY: &'static str = "buck_shot";
  const RICOCHET_KEY: &'static str = "allow_ricochet";

  /// Reads every ammo section of `items`, whose rounds may launch one of `projectiles`, and adds each to `references`.
  pub(crate) fn read_all(
    items: &ObjectSections<'_>,
    projectiles: &LaunchedProjectiles,
    references: &mut ImportedReferences,
  ) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for item in items
      .iter()
      .filter(|item| item.alife_class == AlifeClass::CseAlifeItemAmmo)
    {
      references.add(&item.definition_name, "ammo", &item.definition_name);
      text.push(
        &item.definition_name,
        &Self::read(item.section, projectiles.find(&item.definition_name)),
      );
    }

    text
  }

  /// Reads the round of `section`, which launches `projectile` or fires bullets.
  fn read(section: ConfigSection<'_>, projectile: Option<&str>) -> WrittenDefinition {
    let mut round: DefinitionWriter = DefinitionWriter::new::<AmmoDefinition>();

    if let Some(projectile) = projectile {
      round.write("projectile", projectile);
      // What the projectile does is its own, so what the section says of bullets is counted as read.
      section.skip(&Self::BULLET_FACTORS.map(|(_, key)| key));
      section.skip(&[Self::PIERCING_KEY, Self::PELLETS_KEY, Self::RICOCHET_KEY]);
    } else {
      Self::write_bullets(section, &mut round);
    }

    for (field, key) in Self::FACTORS {
      round.write(field, section.get_f32(key).unwrap_or(1.0));
    }

    round.write("can_be_unlimited", section.get_bool("can_be_unlimited") != Some(false));

    round.finish()
  }

  /// Writes what the bullets of `section` do.
  fn write_bullets(section: ConfigSection<'_>, round: &mut DefinitionWriter) {
    round.write("damage_type", HitType::BULLET.damage_type);

    for (field, key) in Self::BULLET_FACTORS {
      round.write(field, section.get_f32(key).unwrap_or(1.0));
    }

    round.write("armor_piercing", section.get_f32(Self::PIERCING_KEY).unwrap_or(0.0));
    round.write(
      "pellets",
      section.get_f32(Self::PELLETS_KEY).unwrap_or(1.0).trunc().max(0.0),
    );
    round.write(
      "is_ricochet_allowed",
      section.get_bool(Self::RICOCHET_KEY) != Some(false),
    );
  }
}
