use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

use serde::Serialize;
use xrf_game_inventory::LoadoutChoice;
use xrf_game_objects::{EntityName, ObjectId};

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;

/// One thing that the player gets as a quest ends.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestReward {
  Money(u32),
  /// Everything of the loadout of this name, its money too.
  Loadout(String),
  Item {
    entity: EntityName,
    count: u32,
  },
}

impl QuestReward {
  /// Pays `rewards` to the player in order, and returns what became of each.
  pub(crate) fn pay_all(rewards: &[Self], api: &mut GameObjectApi<'_>) -> Vec<LogicActionOutcome> {
    rewards
      .iter()
      .map(|reward| LogicActionOutcome {
        text: Arc::from(format!("reward {reward}")),
        error: reward.pay(api).err(),
      })
      .collect()
  }

  /// Gives the reward to the player. Of several items, those given before one that fails stay.
  fn pay(&self, api: &mut GameObjectApi<'_>) -> Result<(), GameActionError> {
    let player: ObjectId = api.get_actor();
    let ScriptContext {
      objects,
      inventory,
      random,
      ..
    } = &mut api.context;

    match self {
      Self::Money(amount) => inventory.give_money(objects, player, *amount)?,
      Self::Loadout(name) => {
        inventory.give_loadout(objects, player, &LoadoutChoice::Named(name.clone()), false, random)?;
      }
      Self::Item { entity, count } => {
        for _ in 0..*count {
          inventory.give(objects, player, entity)?;
        }
      }
    }

    Ok(())
  }
}

impl Display for QuestReward {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Money(amount) => write!(formatter, "{amount} money"),
      Self::Loadout(name) => write!(formatter, "loadout {name}"),
      Self::Item { entity, count } => write!(formatter, "{count} {entity}"),
    }
  }
}
