use xrf_game_definition::DefinitionKind;

/// Definition kind of the patrol paths of a game's levels. A name is `<level>.<name>`, and what uses a patrol asks for
/// it without the level.
#[derive(Clone, Copy, Debug)]
pub struct PatrolKind;

impl DefinitionKind for PatrolKind {
  const NAME: &'static str = "patrol";
}
