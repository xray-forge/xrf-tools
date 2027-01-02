use xrf_game_ballistics::{ExplosionDefinitions, ProjectileDefinitions};
use xrf_game_contract::{CreatureTypes, ItemType};
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::Condition;
use xrf_game_health::ArmorDefinitions;
use xrf_game_inventory::{ItemDefinitions, SlotDefinitions};
use xrf_game_objects::EntityName;
use xrf_game_script::{
  ConditionReads, GameActionCall, GameActionRequirement, QuestReward, RuleDefinition, RuleDefinitions,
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

    for (rule, condition) in self.rules.list_conditions() {
      self.check_counts(condition, |warning| {
        loader.push_warning::<RuleDefinition>(rule, warning);
      });
    }

    for (state_machine, condition) in self.state_machines.list_conditions() {
      self.check_counts(condition, |warning| {
        state_machine.form.push_warning(loader, &state_machine.name, warning);
      });
    }

    for (rule, action) in self.rules.list_actions() {
      if let Some(warning) = self.find_action_warning(action) {
        loader.push_warning::<RuleDefinition>(rule, warning);
      }
    }

    for (state_machine, action) in self.state_machines.list_actions() {
      if let Some(warning) = self.find_action_warning(action) {
        state_machine.form.push_warning(loader, &state_machine.name, warning);
      }
    }

    for (_, quest) in self.state_machines.iter() {
      for reward in quest.list_rewards() {
        if let QuestReward::Item { entity, .. } = reward
          && self.items.get(entity).is_none()
        {
          quest.form.push_warning(
            loader,
            &quest.name,
            format!("rewards with '{entity}', an entity that is no item, so nothing is given"),
          );
        }
      }
    }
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

  /// Gives `warn` a warning for each entity that `condition` counts and that is no item.
  fn check_counts(&self, condition: &Condition, mut warn: impl FnMut(String)) {
    for read in ConditionReads::of(condition).tracked {
      if let WorldRead::Items(entity) = read
        && self.items.get(&entity).is_none()
      {
        warn(format!(
          "counts '{entity}', an entity that is no item, so the count stays 0"
        ));
      }
    }
  }

  /// Returns a warning when the entity that `action` names is of another kind than it takes.
  fn find_action_warning(&self, action: &GameActionCall) -> Option<String> {
    let problem: String = self.find_problem(action.get_requirement()?)?;

    Some(format!("{problem}, so nothing is done"))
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
