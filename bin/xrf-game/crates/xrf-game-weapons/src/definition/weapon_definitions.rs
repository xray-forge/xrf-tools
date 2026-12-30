use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;
use xrf_game_contract::{EntityReferences, ItemTypes};
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;
use xrf_weapon::{WEAPON_ADDON_KINDS, WeaponAddonKind};

use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::ammo_kind::AmmoKind;
use crate::definition::defined_weapon::DefinedWeapon;
use crate::definition::weapon_addon_slot_definition::WeaponAddonSlotDefinition;
use crate::definition::weapon_definition::WeaponDefinition;
use crate::definition::weapon_definition_kind::WeaponDefinitionKind;
use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::definition::weapon_kind::WeaponKind;

/// Firearms, rounds and huds of a game. Firearms and rounds are found by entity, huds by name.
#[derive(Clone, Debug, Default)]
pub struct WeaponDefinitions {
  weapons: BTreeMap<EntityName, DefinedWeapon>,
  ammo: BTreeMap<EntityName, AmmoDefinition>,
  huds: BTreeMap<String, WeaponHudDefinition>,
}

impl WeaponDefinitions {
  /// Reads every weapon, round and hud of `loader`, by the entities that refer to them in `weapon_references` and
  /// `ammo_references`. Addons are named by the config sections that `sections` gives.
  ///
  /// Reports a failure for each weapon that takes no ammo or an entity without rounds, loads a magazine one round at a
  /// time, takes an addon where one is built in or one that is no item by `types`, and for each sound layer without
  /// files.
  pub fn read(
    loader: &mut DefinitionLoader,
    weapon_references: &EntityReferences<WeaponDefinitionKind>,
    ammo_references: &EntityReferences<AmmoKind>,
    types: &ItemTypes,
    sections: &SectionNames,
  ) -> Self {
    let weapons: BTreeMap<String, WeaponDefinition> = loader.read::<WeaponDefinition>();
    let named_ammo: BTreeMap<String, AmmoDefinition> = loader.read::<AmmoDefinition>();
    let ammo: BTreeMap<EntityName, AmmoDefinition> = ammo_references.key_by_entity(&named_ammo);

    for (name, weapon) in &weapons {
      if weapon.ammo.is_empty() {
        loader.push_failure::<WeaponDefinition>(name, "ammo", "is missing, so it has nothing to fire");
      }

      for reference in &weapon.ammo {
        let entity: EntityName = EntityName::new(reference.get_name());

        if loader.is_declared(reference) && !ammo.contains_key(&entity) {
          loader.push_failure::<WeaponDefinition>(name, "ammo", format!("names '{entity}', an entity without rounds"));
        }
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

        for (index, fit) in slot.fits.iter().enumerate() {
          let entity: EntityName = EntityName::new(fit.item.get_name());

          if loader.is_declared(&fit.item) && types.get(&entity).is_none() {
            loader.push_failure::<WeaponDefinition>(
              name,
              &format!("addons.{}.fits.{}.item", Self::get_slot_name(entry.kind), index + 1),
              format!("names '{entity}', an entity that is no item"),
            );
          }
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

    for name in named_ammo
      .iter()
      .filter_map(|(name, ammo)| ammo.damage_type.is_none().then_some(name))
    {
      loader.push_warning::<AmmoDefinition>(name, "names no damage type, so its bullets hurt nobody");
    }

    weapon_references.check_used(loader, &weapons);
    ammo_references.check_used(loader, &named_ammo);

    let weapons: BTreeMap<String, DefinedWeapon> = weapons
      .into_iter()
      .map(|(name, definition)| {
        let weapon: DefinedWeapon = DefinedWeapon {
          ammo_classes: definition
            .ammo
            .iter()
            .map(|ammo| EntityName::new(ammo.get_name()))
            .collect(),
          addons: definition.addons.to_addons(sections),
          definition,
        };

        (name, weapon)
      })
      .collect();

    Self {
      weapons: weapon_references.key_by_entity(&weapons),
      ammo,
      huds: loader.read::<WeaponHudDefinition>(),
    }
  }

  /// Returns the field of a weapon's addons that holds the slot for `kind`.
  const fn get_slot_name(kind: WeaponAddonKind) -> &'static str {
    match kind {
      WeaponAddonKind::Scope => "scope",
      WeaponAddonKind::Silencer => "silencer",
      WeaponAddonKind::GrenadeLauncher => "grenade_launcher",
    }
  }

  /// Returns the firearm of `entity`, or `None` for an entity that is no supported firearm.
  pub fn get(&self, entity: &EntityName) -> Option<&DefinedWeapon> {
    self.weapons.get(entity)
  }

  /// Returns every firearm by entity.
  pub const fn get_weapons(&self) -> &BTreeMap<EntityName, DefinedWeapon> {
    &self.weapons
  }

  /// Returns every round by entity.
  pub const fn get_ammo(&self) -> &BTreeMap<EntityName, AmmoDefinition> {
    &self.ammo
  }

  /// Returns every hud by name.
  pub const fn get_huds(&self) -> &BTreeMap<String, WeaponHudDefinition> {
    &self.huds
  }
}
