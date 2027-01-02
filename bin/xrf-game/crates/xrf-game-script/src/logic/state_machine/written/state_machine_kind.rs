use xrf_game_definition::DefinitionKind;

/// Kind of state machine definitions.
#[derive(Clone, Copy, Debug)]
pub struct StateMachineKind;

impl DefinitionKind for StateMachineKind {
  const NAME: &'static str = "state_machine";

  const IS_LOGIC: bool = true;
}
