use xrf_game_definition::{Definition, DefinitionReference};

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_value_query::GameValueQuery;
use crate::logic::quest::written::quest_kind::QuestKind;
use crate::logic::wake::world_read::WorldRead;

/// Number of a quest that run now, started and not ended: of a quest with parameters any number, of another 0 or 1.
#[derive(Clone, Debug, Definition)]
pub(crate) struct QuestCountQuery {
  /// Quest it counts.
  pub quest: DefinitionReference<QuestKind>,
}

impl GameValueQuery for QuestCountQuery {
  const NAME: &'static str = "quest_count";

  type Subject = ();

  type Value = u32;

  const IS_OPTIONAL: bool = false;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::of_state_machine(self.quest.get_name()))
  }

  fn find(&self, context: &GameQueryContext<'_>, (): ()) -> Option<u32> {
    Some(context.state_machines.count_running(self.quest.get_name()))
  }
}
