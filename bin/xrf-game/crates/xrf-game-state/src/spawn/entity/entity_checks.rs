use xrf_game_ballistics::{ExplosionDefinitions, ProjectileDefinitions};
use xrf_game_contract::{CreatureTypes, ItemType};
use xrf_game_definition::{DefinitionLoader, DefinitionType};
use xrf_game_expression::Condition;
use xrf_game_health::ArmorDefinitions;
use xrf_game_inventory::{ItemDefinitions, SlotDefinitions};
use xrf_game_objects::EntityName;
use xrf_game_script::{
  ConditionReads, GameActionCall, GameActionRequirement, RuleDefinition, RuleDefinitions, StateMachineDefinition,
  StateMachineDefinitions, WorldRead,
};
use xrf_game_weapons::WeaponDefinitions;

use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;

/// Checks of what each entity is against the definitions it names, and against what rules and state machines do with
/// it.
pub(crate) struct EntityChecks<'d> {
  pub(crate) entities: &'d GameEntities,
  pub(crate) slots: &'d SlotDefinitions,
  pub(crate) items: &'d ItemDefinitions,
  pub(crate) weapons: &'d WeaponDefinitions,
  pub(crate) armors: &'d ArmorDefinitions,
  pub(crate) projectiles: &'d ProjectileDefinitions,
  pub(crate) explosions: &'d ExplosionDefinitions,
  pub(crate) creatures: &'d CreatureTypes,
  pub(crate) rules: &'d RuleDefinitions,
  pub(crate) state_machines: &'d StateMachineDefinitions,
}

impl EntityChecks<'_> {
  /// Warns of each entity that is not what it is used as. Skipped after a failure, as what is missing may be what was
  /// refused.
  pub(crate) fn check(&self, loader: &mut DefinitionLoader) {
    if loader.has_failures() {
      return;
    }

    self.check_items(loader);
    self.check_counts::<RuleDefinition>(loader, self.rules.list_conditions());
    self.check_counts::<StateMachineDefinition>(loader, self.state_machines.list_conditions());
    self.check_actions::<RuleDefinition>(loader, self.rules.list_actions());
    self.check_actions::<StateMachineDefinition>(loader, self.state_machines.list_actions());
  }

  /// Warns of a firearm without a weapon, of ammo without rounds and of worn armour without protection, and of an
  /// entity with any of them that is no such item.
  fn check_items(&self, loader: &mut DefinitionLoader) {
    let mut warn = |entity: &EntityName, message: &str| {
      if self.entities.get(entity).is_some() {
        loader.push_warning::<EntityDefinition>(entity.as_str(), message);
      }
    };

    for (entity, item) in self.items.iter() {
      if item.r#type == ItemType::Firearm && self.weapons.get(entity).is_none() {
        warn(entity, "is a firearm and names no weapon, so it does not fire");
      }

      if item.r#type == ItemType::Ammo && !self.weapons.get_ammo().contains_key(entity) {
        warn(entity, "is ammo and names no rounds, so no weapon takes it");
      }

      if item.r#type.is_armor() && self.armors.get(entity).is_none() {
        warn(
          entity,
          "is an outfit or helmet and names no armor, so it protects from nothing",
        );
      }
    }

    for (entity, weapon) in self.weapons.get_weapons() {
      let is_gun: bool = weapon.definition.gun.is_some();

      if !self
        .items
        .get(entity)
        .is_some_and(|item| !is_gun || item.r#type.has_weapon_state())
      {
        warn(entity, "names a gun and is no item with a magazine, so nobody uses it");
      }
    }

    for entity in self.weapons.get_ammo().keys() {
      if !self.items.get(entity).is_some_and(|item| item.r#type == ItemType::Ammo) {
        warn(entity, "names rounds and is no ammo, so nobody carries a box of them");
      }
    }

    for entity in self.armors.list_entities() {
      if !self.items.get(entity).is_some_and(|item| self.slots.is_wearable(item)) {
        warn(entity, "names an armor and is worn in no slot, so it protects nobody");
      }
    }
  }

  /// Warns of each entity that `conditions`, given with the names of their definitions `T`, count and that is no item.
  fn check_counts<'a, T: DefinitionType>(
    &self,
    loader: &mut DefinitionLoader,
    conditions: impl Iterator<Item = (&'a str, &'a Condition)>,
  ) {
    for (name, condition) in conditions {
      for read in ConditionReads::of(condition).tracked {
        if let WorldRead::Items(entity) = read
          && self.items.get(&entity).is_none()
        {
          loader.push_warning::<T>(
            name,
            format!("counts '{entity}', an entity that is no item, so the count stays 0"),
          );
        }
      }
    }
  }

  /// Warns of each of `actions`, given with the names of their definitions `T`, whose entity is of another kind than
  /// the action takes.
  fn check_actions<'a, T: DefinitionType>(
    &self,
    loader: &mut DefinitionLoader,
    actions: impl Iterator<Item = (&'a str, &'a GameActionCall)>,
  ) {
    for (name, action) in actions {
      if let Some(problem) = action
        .get_requirement()
        .and_then(|requirement| self.find_problem(requirement))
      {
        loader.push_warning::<T>(name, format!("{problem}, so nothing is done"));
      }
    }
  }

  /// Returns why the entity of `requirement` is not of the kind it asks for, or `None` where it is.
  fn find_problem(&self, requirement: &GameActionRequirement) -> Option<String> {
    match requirement {
      GameActionRequirement::Item(entity) if self.items.get(entity).is_none() => {
        Some(format!("gives '{entity}', an entity that is no item"))
      }
      GameActionRequirement::Creature(entity) if !self.creatures.is_spawned(entity) => {
        Some(format!("spawns '{entity}', an entity that is no monster or stalker"))
      }
      GameActionRequirement::Projectile(entity) if self.projectiles.get(entity).is_none() => {
        Some(format!("throws '{entity}', an entity that is no projectile"))
      }
      GameActionRequirement::Explosive(entity) if self.explosions.get(entity).is_none() => {
        Some(format!("explodes '{entity}', an entity that has no explosion"))
      }
      _ => None,
    }
  }
}
