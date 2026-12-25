use xrf_game_definition::DefinitionKind;

/// The kind of ammo definitions, each named as the item its rounds come in.
#[derive(Clone, Copy, Debug)]
pub struct AmmoKind;

impl DefinitionKind for AmmoKind {
  const NAME: &'static str = "ammo";
}
