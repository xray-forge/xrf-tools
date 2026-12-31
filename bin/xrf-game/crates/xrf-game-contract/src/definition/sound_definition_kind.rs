use xrf_game_definition::DefinitionKind;

/// Kind of sound definitions, which weapons, items and other makers of sounds refer to.
#[derive(Clone, Copy, Debug)]
pub struct SoundDefinitionKind;

impl DefinitionKind for SoundDefinitionKind {
  const NAME: &'static str = "sound";
}
