use xrf_game_definition::{Definition, DefinitionReference};

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_condition::GameCondition;
use crate::logic::quest::quest_ending::QuestEnding;
use crate::logic::quest::written::quest_kind::QuestKind;
use crate::logic::wake::world_read::WorldRead;

/// Whether a quest has ended, in the `ending` if one is given and in any without. It stays so, as an ended quest never
/// starts again.
#[derive(Clone, Debug, Definition)]
pub struct HasEndedCondition {
  /// Quest it asks about.
  pub quest: DefinitionReference<QuestKind>,
  /// How it ended.
  pub ending: Option<QuestEnding>,
}

impl GameCondition for HasEndedCondition {
  const NAME: &'static str = "has_ended";

  type Subject = ();

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::of_state_machine(self.quest.get_name()))
  }

  fn holds(&self, context: &GameQueryContext<'_>, (): ()) -> bool {
    context
      .state_machines
      .find_state(self.quest.get_name(), None)
      .and_then(|row| QuestEnding::find(&row.state))
      .is_some_and(|ended| self.ending.is_none_or(|ending| ending == ended))
  }
}
