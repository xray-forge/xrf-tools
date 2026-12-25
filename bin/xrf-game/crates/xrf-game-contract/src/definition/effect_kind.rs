use xrf_game_definition::DefinitionKind;

/// The kind of effect definitions, which items and whatever else puts effects on refer to.
#[derive(Clone, Copy, Debug)]
pub struct EffectKind;

impl DefinitionKind for EffectKind {
  const NAME: &'static str = "effect";
}
