use xrf_collections::OrderedMap;
use xrf_game_definition::Definition;
use xrf_game_objects::EntityName;

use crate::logic::quest::quest_reward::QuestReward;
use crate::logic::quest::written::reward_item_definition::RewardItemDefinition;

/// What the player gets as a quest ends.
#[derive(Debug, Definition)]
pub struct RewardsDefinition {
  /// Money given.
  #[field(default = 0, max = 2147483647)]
  pub money: u32,
  /// Items given, each line under a name.
  pub items: OrderedMap<String, RewardItemDefinition>,
}

impl RewardsDefinition {
  /// Returns the rewards in the order they are paid: the money, then the items as written.
  pub(crate) fn into_rewards(self) -> Vec<QuestReward> {
    let Self { money, items } = self;

    (money > 0)
      .then_some(QuestReward::Money(money))
      .into_iter()
      .chain(items.into_iter().map(|(_, line)| QuestReward::Item {
        entity: EntityName::new(line.item.get_name()),
        count: line.count,
      }))
      .collect()
  }
}
