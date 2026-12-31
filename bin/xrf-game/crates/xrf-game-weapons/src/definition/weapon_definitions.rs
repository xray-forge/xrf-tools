use xrf_collections::BTreeMap;
use xrf_game_contract::EntityReferences;
use xrf_game_definition::{DefinitionLoader, DefinitionReference, DefinitionType};
use xrf_game_objects::EntityName;

use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::ammo_kind::AmmoKind;
use crate::definition::defined_weapon::DefinedWeapon;
use crate::definition::weapon_attachment_definition::WeaponAttachmentDefinition;
use crate::definition::weapon_attachment_kind::WeaponAttachmentKind;
use crate::definition::weapon_definition::WeaponDefinition;
use crate::definition::weapon_definition_kind::WeaponDefinitionKind;
use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::definition::weapon_sight::WeaponSight;

/// Firearms, rounds, attachments and huds of a game. Huds are found by name, the others by entity.
#[derive(Clone, Debug, Default)]
pub struct WeaponDefinitions {
  weapons: BTreeMap<EntityName, DefinedWeapon>,
  ammo: BTreeMap<EntityName, AmmoDefinition>,
  attachments: BTreeMap<EntityName, WeaponAttachmentDefinition>,
  huds: BTreeMap<String, WeaponHudDefinition>,
}

impl WeaponDefinitions {
  /// Reads every weapon, round, attachment and hud of `loader`, by the entities that refer to them in
  /// `weapon_references`, `ammo_references` and `attachment_references`.
  ///
  /// `is_projectile` returns whether an entity flies when it is launched.
  ///
  /// Reports a failure for each weapon that takes no ammo or an entity without rounds, lacks what one of its rounds
  /// needs to leave, has no fire mode, or closes after one round though it is filled at once, and for each round whose
  /// projectile does not fly.
  pub fn read(
    loader: &mut DefinitionLoader,
    weapon_references: &EntityReferences<WeaponDefinitionKind>,
    ammo_references: &EntityReferences<AmmoKind>,
    attachment_references: &EntityReferences<WeaponAttachmentKind>,
    is_projectile: impl Fn(&EntityName) -> bool,
  ) -> Self {
    let weapons: BTreeMap<String, WeaponDefinition> = loader.read::<WeaponDefinition>();
    let named_ammo: BTreeMap<String, AmmoDefinition> = loader.read::<AmmoDefinition>();
    let attachments: BTreeMap<String, WeaponAttachmentDefinition> = loader.read::<WeaponAttachmentDefinition>();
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

      Self::check_delivery(loader, name, weapon, &ammo);

      if weapon.fire.modes.is_empty() {
        loader.push_failure::<WeaponDefinition>(
          name,
          "fire.modes",
          "is missing, so a pull of the trigger fires nothing",
        );
      }

      if weapon.reload.is_empty_close && !weapon.reload.is_by_round {
        loader.push_failure::<WeaponDefinition>(
          name,
          "reload.is_empty_close",
          "is for a weapon that loads one round at a time, by `reload.is_by_round`",
        );
      }
    }

    for name in named_ammo
      .iter()
      .filter_map(|(name, ammo)| (ammo.damage_type.is_none() && ammo.projectile.is_none()).then_some(name))
    {
      loader.push_warning::<AmmoDefinition>(name, "names no damage type, so its bullets hurt nobody");
    }

    for (name, projectile) in named_ammo
      .iter()
      .filter_map(|(name, ammo)| Some((name, ammo.projectile.as_ref()?)))
    {
      let entity: EntityName = EntityName::new(projectile.get_name());

      if loader.is_declared(projectile) && !is_projectile(&entity) {
        loader.push_failure::<AmmoDefinition>(
          name,
          "projectile",
          format!("names '{entity}', an entity that never flies"),
        );
      }
    }

    for (name, weapon) in &weapons {
      Self::check_sight::<WeaponDefinition>(loader, name, weapon.sight.as_ref());
    }

    for (name, attachment) in &attachments {
      Self::check_sight::<WeaponAttachmentDefinition>(loader, name, attachment.sight.as_ref());
    }

    weapon_references.check_used(loader, &weapons);
    ammo_references.check_used(loader, &named_ammo);
    attachment_references.check_used(loader, &attachments);

    let weapons: BTreeMap<String, DefinedWeapon> = weapons
      .into_iter()
      .map(|(name, definition)| {
        let weapon: DefinedWeapon = DefinedWeapon {
          ammo_classes: definition
            .ammo
            .iter()
            .map(|ammo| EntityName::new(ammo.get_name()))
            .collect(),
          definition,
        };

        (name, weapon)
      })
      .collect();

    Self {
      weapons: weapon_references.key_by_entity(&weapons),
      ammo,
      attachments: attachment_references.key_by_entity(&attachments),
      huds: loader.read::<WeaponHudDefinition>(),
    }
  }

  /// Reports a failure where the `weapon` named `name` has no `bullet` for a round of `ammo` that fires bullets, or no
  /// `launch` for one that names a projectile.
  fn check_delivery(
    loader: &mut DefinitionLoader,
    name: &str,
    weapon: &WeaponDefinition,
    ammo: &BTreeMap<EntityName, AmmoDefinition>,
  ) {
    let find_round = |is_launched: bool| -> Option<&str> {
      weapon.ammo.iter().map(DefinitionReference::get_name).find(|round| {
        ammo
          .get(&EntityName::new(round))
          .is_some_and(|ammo| ammo.projectile.is_some() == is_launched)
      })
    };

    if weapon.bullet.is_none()
      && let Some(round) = find_round(false)
    {
      loader.push_failure::<WeaponDefinition>(name, "bullet", format!("is missing, and '{round}' fires bullets"));
    }

    if weapon.launch.is_none()
      && let Some(round) = find_round(true)
    {
      loader.push_failure::<WeaponDefinition>(
        name,
        "launch",
        format!("is missing, and '{round}' launches a projectile"),
      );
    }
  }

  /// Reports a failure where the `sight` of the definition `name` zooms out to no less than it magnifies at most.
  fn check_sight<T: DefinitionType>(loader: &mut DefinitionLoader, name: &str, sight: Option<&WeaponSight>) {
    if let Some(WeaponSight {
      magnification,
      zoom: Some(zoom),
      ..
    }) = sight
      && zoom.least_magnification >= *magnification
    {
      loader.push_failure::<T>(
        name,
        "sight.zoom.least_magnification",
        format!("is not below the magnification, {magnification}"),
      );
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

  /// Returns what each attachment does, by entity.
  pub const fn get_attachments(&self) -> &BTreeMap<EntityName, WeaponAttachmentDefinition> {
    &self.attachments
  }

  /// Returns every hud by name.
  pub const fn get_huds(&self) -> &BTreeMap<String, WeaponHudDefinition> {
    &self.huds
  }
}
