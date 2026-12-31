use xrf_game_definition::DefinitionKind;

/// Definition kind of explosions, each shared by the entities that explode with it.
#[derive(Clone, Copy, Debug)]
pub struct ExplosionKind;

impl DefinitionKind for ExplosionKind {
  const NAME: &'static str = "explosion";
}
