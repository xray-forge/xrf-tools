use xrf_game_definition::DefinitionKind;

/// Definition kind of new games, named by the console's `start`, code and scripts.
#[derive(Clone, Copy, Debug)]
pub struct NewGameKind;

impl DefinitionKind for NewGameKind {
  const NAME: &'static str = "new_game";
}
