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
use crate::definition::weapon_gun::WeaponGun;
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
  /// Reports a failure for each weapon without a way to attack or with several. A gun fails without ammo, or with an
  /// entity without rounds, no fire mode, or an end of its reload that does not apply. A weapon that is thrown fails
  /// where its entity does not fly. A failure is reported too for each round whose projectile does not fly, for each
  /// weapon of an entity without a hud, and for each second attack that has another or is thrown.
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
      Self::check_ways(loader, name, weapon);

      if let Some(gun) = &weapon.gun {
        Self::check_gun(loader, name, gun, &ammo);
      }

      if let Some(throw) = &weapon.throw {
        Self::check_throw(loader, name, weapon, throw);
      }

      if let Some(strike) = &weapon.strike {
        strike.reach.check::<WeaponDefinition>(loader, name, "strike.reach");
      }
    }

    Self::check_ammo(loader, &named_ammo, &is_projectile);

    for (name, weapon) in &weapons {
      Self::check_sight::<WeaponDefinition>(loader, name, weapon.sight.as_ref());
    }

    for (name, attachment) in &attachments {
      Self::check_sight::<WeaponAttachmentDefinition>(loader, name, attachment.sight.as_ref());
    }

    let secondaries: BTreeSet<&str> = Self::check_secondaries(loader, &weapons, &attachments);

    Self::check_entities(loader, weapon_references, &weapons, &is_projectile);
    weapon_references.check_used_beside(loader, &weapons, &secondaries);
    ammo_references.check_used(loader, &named_ammo);
    attachment_references.check_used(loader, &attachments);

    let secondaries: BTreeSet<String> = secondaries.into_iter().map(String::from).collect();
    let weapons: BTreeMap<String, DefinedWeapon> = weapons
      .into_iter()
      .map(|(name, definition)| {
        let weapon: DefinedWeapon = DefinedWeapon {
          ammo_classes: definition
            .gun
            .iter()
            .flat_map(|gun| &gun.ammo)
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

  /// Warns of each round of `ammo` that hurts nobody, and reports a failure for one that launches an entity which
  /// `is_projectile` does not take.
  fn check_ammo(
    loader: &mut DefinitionLoader,
    ammo: &BTreeMap<String, AmmoDefinition>,
    is_projectile: impl Fn(&EntityName) -> bool,
  ) {
    for name in ammo
      .iter()
      .filter_map(|(name, ammo)| (ammo.damage_type.is_none() && ammo.projectile.is_none()).then_some(name))
    {
      loader.push_warning::<AmmoDefinition>(name, "names no damage type, so its bullets hurt nobody");
    }

    for (name, projectile) in ammo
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
  }

  /// Reports a failure for each of `weapons` that an entity of `references` is without a hud, and for each that is
  /// thrown where `is_projectile` does not take its entity.
  fn check_entities(
    loader: &mut DefinitionLoader,
    references: &EntityReferences<WeaponDefinitionKind>,
    weapons: &BTreeMap<String, WeaponDefinition>,
    is_projectile: impl Fn(&EntityName) -> bool,
  ) {
    for name in references.list_names() {
      if weapons.get(name).is_some_and(|weapon| weapon.hud.is_none()) {
        loader.push_failure::<WeaponDefinition>(name, "hud", "is missing, and an entity is this weapon");
      }
    }

    for (entity, name) in references.iter() {
      if weapons.get(name).is_some_and(|weapon| weapon.throw.is_some()) && !is_projectile(entity) {
        loader.push_failure::<WeaponDefinition>(name, "throw", format!("is of '{entity}', an entity that never flies"));
      }
    }
  }

  /// Reports a failure for the `weapon` named `name` where it has not exactly one way to attack.
  fn check_ways(loader: &mut DefinitionLoader, name: &str, weapon: &WeaponDefinition) {
    let ways: Vec<&str> = [
      ("gun", weapon.gun.is_some()),
      ("throw", weapon.throw.is_some()),
      ("strike", weapon.strike.is_some()),
    ]
    .into_iter()
    .filter_map(|(way, is_given)| is_given.then_some(way))
    .collect();

    match ways.as_slice() {
      [] => loader.push_failure::<WeaponDefinition>(
        name,
        "gun",
        "is missing, and so are `throw` and `strike`, so it has no attack",
      ),
      [first, others @ ..] => {
        for other in others {
          loader.push_failure::<WeaponDefinition>(
            name,
            other,
            format!("is beside `{first}`, and a weapon attacks in one way"),
          );
        }
      }
    }
  }

  /// Reports a failure for each thing that keeps `gun`, of the weapon named `name`, from loading and firing `ammo`.
  fn check_gun(
    loader: &mut DefinitionLoader,
    name: &str,
    gun: &WeaponGun,
    ammo: &BTreeMap<EntityName, AmmoDefinition>,
  ) {
    if gun.ammo.is_empty() {
      loader.push_failure::<WeaponDefinition>(name, "gun.ammo", "is missing, so it has nothing to fire");
    }

    for reference in &gun.ammo {
      let entity: EntityName = EntityName::new(reference.get_name());

      if loader.is_declared(reference) && !ammo.contains_key(&entity) {
        loader.push_failure::<WeaponDefinition>(
          name,
          "gun.ammo",
          format!("names '{entity}', an entity without rounds"),
        );
      }
    }

    Self::check_delivery(loader, name, gun, ammo);

    if gun.fire.modes.is_empty() {
      loader.push_failure::<WeaponDefinition>(
        name,
        "gun.fire.modes",
        "is missing, so a pull of the trigger fires nothing",
      );
    }

    if gun.reload.is_empty_close && !gun.reload.is_by_round {
      loader.push_failure::<WeaponDefinition>(
        name,
        "gun.reload.is_empty_close",
        "is for a weapon that loads one round at a time, by `is_by_round`",
      );
    }
  }

  /// Reports a failure for a second attack of the `weapon` named `name`, which is thrown by `throw`, and for a throw
  /// that gains no speed as it is held.
  fn check_throw(loader: &mut DefinitionLoader, name: &str, weapon: &WeaponDefinition, throw: &WeaponThrow) {
    if weapon.secondary.is_some() {
      loader.push_failure::<WeaponDefinition>(name, "secondary", "is of a weapon that is thrown, which has one attack");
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

  /// Reports a failure where `gun`, of the weapon named `name`, has no `bullet` for a round of `ammo` that fires
  /// bullets, or no `launch` for one that names a projectile.
  fn check_delivery(
    loader: &mut DefinitionLoader,
    name: &str,
    gun: &WeaponGun,
    ammo: &BTreeMap<EntityName, AmmoDefinition>,
  ) {
    let find_round = |is_launched: bool| -> Option<&str> {
      gun.ammo.iter().map(DefinitionReference::get_name).find(|round| {
        ammo
          .get(&EntityName::new(round))
          .is_some_and(|ammo| ammo.projectile.is_some() == is_launched)
      })
    };

    if gun.bullet.is_none()
      && let Some(round) = find_round(false)
    {
      loader.push_failure::<WeaponDefinition>(name, "gun.bullet", format!("is missing, and '{round}' fires bullets"));
    }

    if gun.launch.is_none()
      && let Some(round) = find_round(true)
    {
      loader.push_failure::<WeaponDefinition>(
        name,
        "gun.launch",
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
