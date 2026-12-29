use xrf_game_definition::DefinitionKind;

/// Definition kind of loadouts, named by creatures, new games and scripts.
#[derive(Clone, Copy, Debug)]
pub struct LoadoutKind;

impl DefinitionKind for LoadoutKind {
  const NAME: &'static str = "loadout";
}
