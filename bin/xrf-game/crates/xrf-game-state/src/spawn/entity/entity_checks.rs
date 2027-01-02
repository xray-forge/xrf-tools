use xrf_game_ballistics::{ExplosionDefinitions, ProjectileDefinitions};
use xrf_game_contract::{CreatureTypes, ItemType};
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::ArmorDefinitions;
use xrf_game_inventory::{ItemDefinitions, SlotDefinitions};
use xrf_game_objects::EntityName;
use xrf_game_script::{
  EntityRoles, GameActionCall, QuestReward, RuleDefinition, RuleDefinitions, StateMachineDefinitions,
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

    let roles: EntityRoles<'_> = EntityRoles {
      items: self.items,
      creatures: self.creatures,
      projectiles: self.projectiles,
      explosions: self.explosions,
    };

    for (rule, condition) in self.rules.list_conditions() {
      for problem in roles.list_count_problems(condition) {
        loader.push_warning::<RuleDefinition>(rule, format!("{problem}, so the count stays 0"));
      }
    }

    for (rule, action) in self.rules.list_actions() {
      for warning in self.list_action_warnings(roles, action) {
        loader.push_warning::<RuleDefinition>(rule, warning);
      }
    }

    for (_, state_machine) in self.state_machines.iter() {
      let counts = state_machine
        .transitions
        .iter()
        .filter_map(|transition| transition.condition.as_ref())
        .flat_map(|condition| roles.list_count_problems(condition))
        .map(|problem| format!("{problem}, so the count stays 0"));
      let actions = state_machine
        .list_actions()
        .flat_map(|action| self.list_action_warnings(roles, action));
      let rewards = state_machine.list_rewards().filter_map(|reward| match reward {
        QuestReward::Item { entity, .. } => roles
          .find_reward_problem(entity)
          .map(|problem| format!("{problem}, so nothing is given")),
        QuestReward::Money(_) | QuestReward::Loadout(_) => None,
      });

      for warning in counts.chain(actions).chain(rewards) {
        state_machine.form.push_warning(loader, &state_machine.name, warning);
      }
    }
  }

  /// Returns a warning for each entity that `action` names, or gives a quest it starts, and that is of another kind
  /// than it is used as.
  fn list_action_warnings(&self, roles: EntityRoles<'_>, action: &GameActionCall) -> Vec<String> {
    let problem: Option<String> = action
      .get_requirement()
      .and_then(|requirement| roles.find_action_problem(requirement))
      .map(|problem| format!("{problem}, so nothing is done"));
    let started = action.get_started_quest().into_iter().flat_map(|start| {
      let quest: &str = start.quest.get_name();

      self
        .state_machines
        .find(quest)
        .and_then(|id| self.state_machines.get(id))
        .map(|declared| roles.list_quest_problems(declared, |parameter| start.find_written(parameter)))
        .unwrap_or_default()
        .into_iter()
        .map(move |problem| format!("starts '{quest}', which {problem}, so it does not start"))
    });

    problem.into_iter().chain(started).collect()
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
}
