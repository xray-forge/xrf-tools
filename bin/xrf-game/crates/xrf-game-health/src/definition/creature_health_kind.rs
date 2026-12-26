use xrf_game_definition::DefinitionKind;

/// Definition kind of creature health. Creatures that name the same definition share it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureHealthKind;

impl DefinitionKind for CreatureHealthKind {
  const NAME: &'static str = "creature_health";
}
