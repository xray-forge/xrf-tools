use xrf_game_definition::DefinitionKind;

/// The kind of hit immunity definitions, each shared by the creatures naming it.
#[derive(Clone, Copy, Debug)]
pub struct HitImmunitiesKind;

impl DefinitionKind for HitImmunitiesKind {
  const NAME: &'static str = "hit_immunities";
}
