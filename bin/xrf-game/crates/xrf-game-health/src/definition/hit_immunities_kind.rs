use xrf_game_definition::DefinitionKind;

/// Definition kind of hit immunities. Creatures that name the same definition share it.
#[derive(Clone, Copy, Debug)]
pub struct HitImmunitiesKind;

impl DefinitionKind for HitImmunitiesKind {
  const NAME: &'static str = "hit_immunities";
}
