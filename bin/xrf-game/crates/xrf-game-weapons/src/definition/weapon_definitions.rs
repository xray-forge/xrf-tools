use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;
use xrf_game_definition::DefinitionLoader;
use xrf_weapon::{WEAPON_ADDON_KINDS, WeaponAddonKind};

use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::defined_weapon::DefinedWeapon;
use crate::definition::weapon_addon_slot_definition::WeaponAddonSlotDefinition;
use crate::definition::weapon_definition::WeaponDefinition;
use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::definition::weapon_kind::WeaponKind;

/// Every firearm and round a game knows, read once with its definitions, by the section objects made of it name, and
/// every hud firearms are drawn by, by its own name.
#[derive(Clone, Debug, Default)]
pub struct WeaponDefinitions {
  weapons: BTreeMap<String, DefinedWeapon>,
  ammo: BTreeMap<String, AmmoDefinition>,
  huds: BTreeMap<String, WeaponHudDefinition>,
}

impl WeaponDefinitions {
  /// Reads every weapon, round and hud of `loader`, weapons and rounds put under the sections `sections` says they are
  /// for.
  ///
  /// A weapon taking no ammo is a failure, as is one loading a magazine a round at a time, one taking an addon where it
  /// has one built in, and a layer of its sounds naming none.
  pub fn read(loader: &mut DefinitionLoader, sections: &SectionNames) -> Self {
    let weapons: BTreeMap<String, WeaponDefinition> = loader.read::<WeaponDefinition>();
    let ammo: BTreeMap<String, AmmoDefinition> = loader.read::<AmmoDefinition>();

    for (name, weapon) in &weapons {
      if weapon.ammo.is_empty() {
        loader.push_failure::<WeaponDefinition>(name, "ammo", "is missing, so it has nothing to fire");
      }

      for entry in WEAPON_ADDON_KINDS {
        let slot: &WeaponAddonSlotDefinition = weapon.addons.get_slot(entry.kind);

        if slot.is_built_in && !slot.fits.is_empty() {
          loader.push_failure::<WeaponDefinition>(
            name,
            &format!("addons.{}.is_built_in", Self::get_slot_name(entry.kind)),
            "leaves no room for what `fits` lists",
          );
        }
      }

      for line in weapon.sounds.list_lines() {
        for (index, layer) in line.layers.iter().enumerate() {
          if layer.files.is_empty() {
            loader.push_failure::<WeaponDefinition>(
              name,
              &format!("sounds.{}.{}.files", line.field, index + 1),
              "is missing, so the layer has nothing to play",
            );
          }
        }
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

    Self {
      weapons: sections
        .key_by_section(weapons)
        .into_iter()
        .map(|(section, definition)| {
          let weapon: DefinedWeapon = DefinedWeapon {
            ammo_classes: definition
              .ammo
              .iter()
              .map(|ammo| String::from(sections.get_section(ammo.get_name())))
              .collect(),
            addons: definition.addons.to_addons(sections),
            definition,
          };

          (section, weapon)
        })
        .collect(),
      ammo: sections.key_by_section(ammo),
      huds: loader.read::<WeaponHudDefinition>(),
    }
  }

  /// The field of a weapon's addons its place for `kind` is written in.
  const fn get_slot_name(kind: WeaponAddonKind) -> &'static str {
    match kind {
      WeaponAddonKind::Scope => "scope",
      WeaponAddonKind::Silencer => "silencer",
      WeaponAddonKind::GrenadeLauncher => "grenade_launcher",
    }
  }

  /// The firearm of `section`; `None` for a section that makes none modelled here.
  pub fn get(&self, section: &str) -> Option<&DefinedWeapon> {
    self.weapons.get(section)
  }

  /// Every firearm by section.
  pub const fn get_weapons(&self) -> &BTreeMap<String, DefinedWeapon> {
    &self.weapons
  }

  /// Every round by section.
  pub const fn get_ammo(&self) -> &BTreeMap<String, AmmoDefinition> {
    &self.ammo
  }

  /// Every hud by name.
  pub const fn get_huds(&self) -> &BTreeMap<String, WeaponHudDefinition> {
    &self.huds
  }
}
