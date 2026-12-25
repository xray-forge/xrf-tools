use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;
use xrf_game_definition::DefinitionLoader;

use crate::config::weapon_kind::WeaponKind;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::weapon_definition::WeaponDefinition;

/// Every firearm and round a game knows, read once with its definitions, by the section objects made of it name.
#[derive(Clone, Debug, Default)]
pub struct WeaponDefinitions {
  weapons: BTreeMap<String, WeaponDefinition>,
  ammo: BTreeMap<String, AmmoDefinition>,
  /// The ammo sections each weapon takes, in its definition's order.
  ammo_classes: BTreeMap<String, Vec<String>>,
}

impl WeaponDefinitions {
  /// Reads every weapon and round of `loader`, put under the sections `sections` says they are for.
  ///
  /// A weapon taking no ammo is a failure, as is one loading a magazine a round at a time.
  pub fn read(loader: &mut DefinitionLoader, sections: &SectionNames) -> Self {
    let weapons: BTreeMap<String, WeaponDefinition> = loader.read::<WeaponDefinition>();
    let ammo: BTreeMap<String, AmmoDefinition> = loader.read::<AmmoDefinition>();

    for (name, weapon) in &weapons {
      if weapon.ammo.is_empty() {
        loader.push_failure::<WeaponDefinition>(name, "ammo", "is missing, so it has nothing to fire");
      }

      if weapon.kind == WeaponKind::Magazined {
        for (path, is_set) in [
          ("reload.is_by_round", weapon.reload.is_by_round),
          ("reload.is_empty_close", weapon.reload.is_empty_close),
        ] {
          if is_set {
            loader.push_failure::<WeaponDefinition>(name, path, "is for a shotgun, and a magazine is filled whole");
          }
        }
      }
    }

    let weapons: BTreeMap<String, WeaponDefinition> = sections.key_by_section(weapons);

    Self {
      ammo_classes: weapons
        .iter()
        .map(|(section, weapon)| {
          let ammo: Vec<String> = weapon
            .ammo
            .iter()
            .map(|ammo| String::from(sections.get_section(ammo.get_name())))
            .collect();

          (section.clone(), ammo)
        })
        .collect(),
      ammo: sections.key_by_section(ammo),
      weapons,
    }
  }

  /// The firearm of `section`; `None` for a section that makes none modelled here.
  pub fn get(&self, section: &str) -> Option<&WeaponDefinition> {
    self.weapons.get(section)
  }

  /// The ammo sections a weapon of `section` takes; none for anything else.
  pub fn get_ammo_classes(&self, section: &str) -> &[String] {
    self.ammo_classes.get(section).map_or(&[], Vec::as_slice)
  }

  /// Every firearm by section.
  pub const fn get_weapons(&self) -> &BTreeMap<String, WeaponDefinition> {
    &self.weapons
  }

  /// Every round by section.
  pub const fn get_ammo(&self) -> &BTreeMap<String, AmmoDefinition> {
    &self.ammo
  }
}
