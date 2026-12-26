use xrf_game_definition::DefinitionKind;

/// Definition kind of ammo. Each definition is named as the item its rounds come in.
#[derive(Clone, Copy, Debug)]
pub struct AmmoKind;

impl DefinitionKind for AmmoKind {
  const NAME: &'static str = "ammo";
}
