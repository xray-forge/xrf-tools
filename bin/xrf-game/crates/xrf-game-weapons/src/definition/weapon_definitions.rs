use xrf_collections::{BTreeMap, BTreeSet};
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
use crate::definition::weapon_throw::WeaponThrow;

/// Weapons, rounds, attachments and huds of a game. Huds and second attacks are found by name, the others by entity.
#[derive(Clone, Debug, Default)]
pub struct WeaponDefinitions {
  weapons: BTreeMap<EntityName, DefinedWeapon>,
  /// Weapons that others, or attachments, have as their second attack.
  secondaries: BTreeMap<String, DefinedWeapon>,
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
  /// Reports a failure for each weapon that neither takes ammo nor is thrown, or does both. One that takes ammo fails
  /// without what a shot needs, or with an entity without rounds, no fire mode, or an end of its reload that does not
  /// apply. One that is thrown fails where its entity does not fly. A failure is reported too for each round whose
  /// projectile does not fly, for each weapon of an entity without a hud, and for each second attack that has another
  /// or is thrown.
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
      if let Some(throw) = &weapon.throw {
        Self::check_throw(loader, name, weapon, throw);

        continue;
      }

      if weapon.ammo.is_empty() {
        loader.push_failure::<WeaponDefinition>(
          name,
          "ammo",
          "is missing, so it has nothing to fire, and it has no `throw`",
        );
      } else {
        for field in Self::list_shot_fields(weapon)
          .into_iter()
          .filter_map(|(field, is_given)| (!is_given).then_some(field))
        {
          loader.push_failure::<WeaponDefinition>(name, field, "is missing, and the weapon takes ammo");
        }
      }

      for reference in &weapon.ammo {
        let entity: EntityName = EntityName::new(reference.get_name());

        if loader.is_declared(reference) && !ammo.contains_key(&entity) {
          loader.push_failure::<WeaponDefinition>(name, "ammo", format!("names '{entity}', an entity without rounds"));
        }
      }

      Self::check_delivery(loader, name, weapon, &ammo);

      if weapon.fire.as_ref().is_some_and(|fire| fire.modes.is_empty()) {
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

    let secondaries: BTreeSet<&str> = Self::check_secondaries(loader, &weapons, &attachments);

    for name in weapon_references.list_names() {
      if weapons.get(name).is_some_and(|weapon| weapon.hud.is_none()) {
        loader.push_failure::<WeaponDefinition>(name, "hud", "is missing, and an entity is this weapon");
      }
    }

    for (entity, name) in weapon_references.iter() {
      if weapons.get(name).is_some_and(|weapon| weapon.throw.is_some()) && !is_projectile(entity) {
        loader.push_failure::<WeaponDefinition>(name, "throw", format!("is of '{entity}', an entity that never flies"));
      }
    }

    weapon_references.check_used_beside(loader, &weapons, &secondaries);
    ammo_references.check_used(loader, &named_ammo);
    attachment_references.check_used(loader, &attachments);

    let secondaries: BTreeSet<String> = secondaries.into_iter().map(String::from).collect();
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
      secondaries: weapons
        .into_iter()
        .filter(|(name, _)| secondaries.contains(name))
        .collect(),
      ammo,
      attachments: attachment_references.key_by_entity(&attachments),
      huds: loader.read::<WeaponHudDefinition>(),
    }
  }

  /// Lists the fields that a weapon needs to fire ammo, with whether `weapon` gives each.
  fn list_shot_fields(weapon: &WeaponDefinition) -> [(&'static str, bool); 6] {
    [
      ("magazine_size", weapon.magazine_size.is_some()),
      ("fire", weapon.fire.is_some()),
      ("dispersion", weapon.dispersion.is_some()),
      ("recoil", weapon.recoil.is_some()),
      ("misfire", weapon.misfire.is_some()),
      ("wear", weapon.wear.is_some()),
    ]
  }

  /// Reports a failure for each field that the `weapon` named `name` gives and that does nothing for one thrown by
  /// `throw`, and for a throw that gains no speed as it is held.
  fn check_throw(loader: &mut DefinitionLoader, name: &str, weapon: &WeaponDefinition, throw: &WeaponThrow) {
    let others: [(&str, bool); 4] = [
      ("ammo", !weapon.ammo.is_empty()),
      ("bullet", weapon.bullet.is_some()),
      ("launch", weapon.launch.is_some()),
      ("secondary", weapon.secondary.is_some()),
    ];

    for field in Self::list_shot_fields(weapon)
      .into_iter()
      .chain(others)
      .filter_map(|(field, is_given)| is_given.then_some(field))
    {
      loader.push_failure::<WeaponDefinition>(name, field, "is for a weapon that takes ammo, and this one is thrown");
    }

    if let Some(charge) = throw.charge
      && charge.full_speed <= charge.start_speed
    {
      loader.push_failure::<WeaponDefinition>(
        name,
        "throw.charge.full_speed",
        format!("is not above the start speed, {}", charge.start_speed),
      );
    }
  }

  /// Returns the names of the second attacks of `weapons` and `attachments`. Reports a failure for each that has a
  /// second attack of its own, or is thrown.
  fn check_secondaries<'a>(
    loader: &mut DefinitionLoader,
    weapons: &'a BTreeMap<String, WeaponDefinition>,
    attachments: &'a BTreeMap<String, WeaponAttachmentDefinition>,
  ) -> BTreeSet<&'a str> {
    let secondaries: BTreeSet<&str> = weapons
      .values()
      .map(|weapon| &weapon.secondary)
      .chain(attachments.values().map(|attachment| &attachment.secondary))
      .flatten()
      .map(DefinitionReference::get_name)
      .collect();

    for name in &secondaries {
      if weapons.get(*name).is_some_and(|weapon| weapon.secondary.is_some()) {
        loader.push_failure::<WeaponDefinition>(
          name,
          "secondary",
          "is on a weapon that is a second attack itself, so nobody would reach it",
        );
      }

      if weapons.get(*name).is_some_and(|weapon| weapon.throw.is_some()) {
        loader.push_failure::<WeaponDefinition>(name, "throw", "is of a second attack, which stays on its weapon");
      }
    }

    secondaries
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

  /// Returns the weapon of `entity`, or `None` for an entity that is none.
  pub fn get(&self, entity: &EntityName) -> Option<&DefinedWeapon> {
    self.weapons.get(entity)
  }

  /// Returns the second attack that `reference` names.
  pub fn get_secondary(&self, reference: &DefinitionReference<WeaponDefinitionKind>) -> Option<&DefinedWeapon> {
    self.secondaries.get(reference.get_name())
  }

  /// Returns every weapon by entity.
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
