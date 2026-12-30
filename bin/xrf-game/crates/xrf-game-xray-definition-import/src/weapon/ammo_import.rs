use xray_spawn::AlifeClass;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_weapons::AmmoDefinition;

use crate::damage::hit_type::HitType;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_section::ConfigSection;
use crate::import::definition_text::DefinitionText;
use crate::import::object_sections::ObjectSections;

/// Import of a tree's ammo sections, read as `CCartridge::Load` does.
pub(crate) struct AmmoImport;

impl AmmoImport {
  /// File for ammo, under a tree's `definitions`.
  const PATH: &'static str = "weapons/ammo.ltx";

  /// Field of each factor and the key it is read from.
  const FACTORS: [(&'static str, &'static str); 7] = [
    ("distance_factor", "k_dist"),
    ("dispersion_factor", "k_disp"),
    ("camera_dispersion_factor", "k_cam_dispersion"),
    ("hit_factor", "k_hit"),
    ("impulse_factor", "k_impulse"),
    ("speed_factor", "k_bullet_speed"),
    ("wear_factor", "impair"),
  ];

  /// Reads every ammo section of `items`, and adds each to `references`.
  pub(crate) fn read_all(items: &ObjectSections<'_>, references: &mut ImportedReferences) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for item in items
      .iter()
      .filter(|item| item.alife_class == AlifeClass::CseAlifeItemAmmo)
    {
      references.add(&item.definition_name, "ammo", &item.definition_name);
      text.push(&item.definition_name, &Self::read(item.section));
    }

    text
  }

  fn read(section: ConfigSection<'_>) -> WrittenDefinition {
    let mut round: DefinitionWriter = DefinitionWriter::new::<AmmoDefinition>();

    round.write("damage_type", HitType::BULLET.damage_type);

    for (field, key) in Self::FACTORS {
      round.write(field, section.get_f32(key).unwrap_or(1.0));
    }

    round.write("armor_piercing", section.get_f32("k_ap").unwrap_or(0.0));
    round.write("pellets", section.get_f32("buck_shot").unwrap_or(1.0).trunc().max(0.0));

    for (field, key) in [
      ("is_ricochet_allowed", "allow_ricochet"),
      ("can_be_unlimited", "can_be_unlimited"),
    ] {
      round.write(field, section.get_bool(key) != Some(false));
    }

    round.finish()
  }
}
