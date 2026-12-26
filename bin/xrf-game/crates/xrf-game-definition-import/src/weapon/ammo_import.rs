use xrf_collections::BTreeSet;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_weapons::AmmoDefinition;
use xrf_ltx::{Ltx, Section};
use xrf_spawn::{AlifeClass, ClsId};

use crate::import::definition_text::DefinitionText;

/// The rounds of a tree's ammo sections, as `CCartridge::Load` reads them.
pub(crate) struct AmmoImport;

impl AmmoImport {
  /// The file rounds are written to, under a tree's `definitions`.
  const PATH: &'static str = "weapons/ammo.ltx";

  /// Each factor's field and the key it is read from.
  const FACTORS: [(&'static str, &'static str); 7] = [
    ("distance_factor", "k_dist"),
    ("dispersion_factor", "k_disp"),
    ("camera_dispersion_factor", "k_cam_dispersion"),
    ("hit_factor", "k_hit"),
    ("impulse_factor", "k_impulse"),
    ("speed_factor", "k_bullet_speed"),
    ("wear_factor", "impair"),
  ];

  /// Reads every ammo section of `system` in its order, returning the names written and their file.
  pub(crate) fn read_all(system: &Ltx) -> (BTreeSet<String>, DefinitionText) {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);
    let mut names: BTreeSet<String> = BTreeSet::new();

    for (name, section) in system {
      let is_ammo: bool = section
        .get("class")
        .and_then(ClsId::from_class_name)
        .is_some_and(|class| AlifeClass::from_cls_id(&class) == AlifeClass::CseAlifeItemAmmo);

      // A name written before is told of with its item.
      if is_ammo && names.insert(DefinitionText::get_name(name)) {
        text.push(&DefinitionText::get_name(name), &Self::read(section));
      }
    }

    (names, text)
  }

  fn read(section: &Section) -> WrittenDefinition {
    let mut round: DefinitionWriter = DefinitionWriter::new::<AmmoDefinition>();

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
