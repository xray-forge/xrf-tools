use xrf_game_contract::DamageTypeKind;
use xrf_game_definition::DefinitionReferenceMap;

/// Numbers by the names of damage types, such as the factor on the hits of each.
pub type DamageTypeValues = DefinitionReferenceMap<DamageTypeKind, f32>;
