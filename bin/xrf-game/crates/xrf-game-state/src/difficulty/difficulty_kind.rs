use xrf_game_definition::DefinitionKind;

/// Definition kind of difficulties. A game may have any number of them, such as one for combat and one for trade.
#[derive(Clone, Copy, Debug)]
pub struct DifficultyKind;

impl DefinitionKind for DifficultyKind {
  const NAME: &'static str = "difficulty";
}
