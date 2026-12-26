use xrf_game_definition::DefinitionKind;

/// Kind of effect definitions, which items and other sources of effects refer to.
#[derive(Clone, Copy, Debug)]
pub struct EffectKind;

impl DefinitionKind for EffectKind {
  const NAME: &'static str = "effect";
}
