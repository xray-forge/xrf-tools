use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_spawn::{AlifeClass, ClsId};

use crate::import::definition_import_file::DefinitionImportFile;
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

  /// Reads every ammo section of `system` in its order, answering the names written and their file; none where there is
  /// no ammo.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from the file as it is.
  pub(crate) fn read_all(system: &Ltx) -> XrfResult<(BTreeSet<String>, Option<DefinitionImportFile>)> {
    let mut text: DefinitionText = DefinitionText::default();
    let mut names: BTreeSet<String> = BTreeSet::new();

    for (name, section) in system {
      let is_ammo: bool = section
        .get("class")
        .and_then(ClsId::from_class_name)
        .is_some_and(|class| AlifeClass::from_cls_id(&class) == AlifeClass::CseAlifeItemAmmo);

      // A name written before is told of with its item.
      if is_ammo && names.insert(DefinitionText::get_name(name)) {
        Self::write(name, section, &mut text);
      }
    }

    let file: Option<DefinitionImportFile> = if names.is_empty() {
      None
    } else {
      Some(text.into_file(Self::PATH)?)
    };

    Ok((names, file))
  }

  /// Writes the round, leaving out what stands at the game's default.
  fn write(name: &str, section: &Section, text: &mut DefinitionText) {
    text.push_header(&format!("ammo.{}", DefinitionText::get_name(name)));

    for (field, key) in Self::FACTORS {
      if let Some(factor) = section.get_f32(key).filter(|factor| *factor != 1.0) {
        text.push_field(field, factor);
      }
    }

    if let Some(piercing) = section.get_f32("k_ap").filter(|piercing| *piercing != 0.0) {
      text.push_field("armor_piercing", piercing);
    }

    if let Some(pellets) = section.get_f32("buck_shot").map(|pellets| pellets.trunc().max(0.0))
      && pellets != 1.0
    {
      text.push_field("pellets", pellets);
    }

    for (field, key) in [
      ("is_ricochet_allowed", "allow_ricochet"),
      ("can_be_unlimited", "can_be_unlimited"),
    ] {
      if section.get_bool(key) == Some(false) {
        text.push_field(field, false);
      }
    }
  }
}
