use xrf_game_definition::DefinitionKind;

/// Definition kind of the levels of a game's world, each under the name of its directory in the tree's `levels`.
#[derive(Clone, Copy, Debug)]
pub struct LevelKind;

impl DefinitionKind for LevelKind {
  const NAME: &'static str = "level";
}
