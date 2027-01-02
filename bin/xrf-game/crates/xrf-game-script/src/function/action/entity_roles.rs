use xrf_game_ballistics::{ExplosionDefinitions, ProjectileDefinitions};
use xrf_game_contract::CreatureTypes;
use xrf_game_expression::{Condition, ExpressionParameter};
use xrf_game_inventory::ItemDefinitions;
use xrf_game_objects::EntityName;

use crate::function::action::game_action_call::GameActionCall;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::quest::quest_reward::QuestReward;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::wake::world_read::WorldRead;

/// What an entity can be used as: an item, a creature, a projectile, an explosive.
///
/// The entity of a parameter, still written as `param.item`, is used well as far as anyone knows.
#[derive(Clone, Copy)]
pub struct EntityRoles<'d> {
  pub items: &'d ItemDefinitions,
  pub creatures: &'d CreatureTypes,
  pub projectiles: &'d ProjectileDefinitions,
  pub explosions: &'d ExplosionDefinitions,
}

impl EntityRoles<'_> {
  /// Returns why the entity of `requirement` is not of the kind it asks for, or `None` where it is.
  pub fn find_action_problem(&self, requirement: &GameActionRequirement) -> Option<String> {
    if requirement.get_entity().is_some_and(Self::is_parameter) {
      return None;
    }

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

  /// Returns why `entity` is no reward, or `None` where it is one.
  pub fn find_reward_problem(&self, entity: &EntityName) -> Option<String> {
    self
      .is_no_item(entity)
      .then(|| format!("rewards with '{entity}', an entity that is no item"))
  }

  /// Returns why each entity that `condition` counts is never there, of those that are not.
  pub fn list_count_problems(&self, condition: &Condition) -> Vec<String> {
    Self::list_counted(condition)
      .into_iter()
      .filter_map(|entity| self.find_count_problem(&entity))
      .collect()
  }

  /// Returns why the `quest` cannot use the entities that its parameters name, each of which `get_value` gives by its
  /// text, as `param.item`. One that it gives nothing for is passed over.
  pub fn list_quest_problems(
    &self,
    quest: &DeclaredStateMachine,
    get_value: impl Fn(&str) -> Option<String>,
  ) -> Vec<String> {
    let find_entity = |entity: &EntityName| -> Option<EntityName> {
      Self::is_parameter(entity)
        .then(|| get_value(entity.as_str()))
        .flatten()
        .map(|name| EntityName::new(&name))
    };
    let actions = quest
      .list_actions()
      .filter_map(GameActionCall::get_requirement)
      .filter_map(|requirement| {
        let entity: EntityName = find_entity(requirement.get_entity()?)?;

        self.find_action_problem(&requirement.with_entity(entity))
      });
    let rewards = quest.list_rewards().filter_map(|reward| match reward {
      QuestReward::Item { entity, .. } => self.find_reward_problem(&find_entity(entity)?),
      QuestReward::Money(_) | QuestReward::Loadout(_) => None,
    });
    let counts = quest
      .transitions
      .iter()
      .filter_map(|transition| transition.condition.as_ref())
      .flat_map(Self::list_counted)
      .filter_map(|entity| self.find_count_problem(&find_entity(&entity)?));

    actions.chain(rewards).chain(counts).collect()
  }

  fn find_count_problem(&self, entity: &EntityName) -> Option<String> {
    self
      .is_no_item(entity)
      .then(|| format!("counts '{entity}', an entity that is no item"))
  }

  fn is_no_item(&self, entity: &EntityName) -> bool {
    !Self::is_parameter(entity) && self.items.get(entity).is_none()
  }

  fn is_parameter(entity: &EntityName) -> bool {
    ExpressionParameter::find_name(entity.as_str()).is_some()
  }

  fn list_counted(condition: &Condition) -> Vec<EntityName> {
    ConditionReads::of(condition)
      .tracked
      .into_iter()
      .filter_map(|read| match read {
        WorldRead::Items(entity) => Some(entity),
        _ => None,
      })
      .collect()
  }
}
