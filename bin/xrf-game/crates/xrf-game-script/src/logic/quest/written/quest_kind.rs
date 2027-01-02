use xrf_game_definition::DefinitionKind;

use crate::logic::state_machine::written::state_machine_kind::StateMachineKind;

/// Kind of quest definitions.
#[derive(Clone, Copy, Debug)]
pub struct QuestKind;

impl DefinitionKind for QuestKind {
  const NAME: &'static str = "quest";

  const IS_LOGIC: bool = true;

  fn get_wider() -> Option<&'static str> {
    Some(StateMachineKind::NAME)
  }
}
