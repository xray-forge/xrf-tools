use xrf_game_definition::DefinitionKind;

/// Definition kind of slots, which creatures have and items fit.
#[derive(Clone, Copy, Debug)]
pub struct SlotKind;

impl DefinitionKind for SlotKind {
  const NAME: &'static str = "slot";
}
