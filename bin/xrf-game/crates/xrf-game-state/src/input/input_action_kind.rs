use xrf_game_definition::DefinitionKind;

/// Definition kind of the actions that a player binds to keys, beside those the game has itself, such as `jump`.
#[derive(Clone, Copy, Debug)]
pub struct InputActionKind;

impl DefinitionKind for InputActionKind {
  const NAME: &'static str = "input_action";
}
