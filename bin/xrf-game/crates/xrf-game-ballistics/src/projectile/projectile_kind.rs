use xrf_game_definition::DefinitionKind;

/// Definition kind of projectiles, each shared by the entities that fly as it does.
#[derive(Clone, Copy, Debug)]
pub struct ProjectileKind;

impl DefinitionKind for ProjectileKind {
  const NAME: &'static str = "projectile";
}
