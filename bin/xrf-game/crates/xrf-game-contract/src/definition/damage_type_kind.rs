use xrf_game_definition::DefinitionKind;

/// Kind of damage type definitions, which name what a hit is made of.
#[derive(Clone, Copy, Debug)]
pub struct DamageTypeKind;

impl DefinitionKind for DamageTypeKind {
  const NAME: &'static str = "damage_type";
}
