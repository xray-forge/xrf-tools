use xrf_game_definition::DefinitionKind;

/// Definition kind of the patrol paths of a game's levels, each read with its level. A name is `<level>.<name>`, and
/// what uses a patrol asks for it on a level by the second part.
#[derive(Clone, Copy, Debug)]
pub struct PatrolKind;

impl DefinitionKind for PatrolKind {
  const NAME: &'static str = "patrol";
}
