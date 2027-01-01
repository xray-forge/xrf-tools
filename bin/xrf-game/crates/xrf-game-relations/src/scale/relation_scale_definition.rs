use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_definition::Definition;

use crate::scale::relation_level_definition::RelationLevelDefinition;
use crate::scale::relation_scale_kind::RelationScaleKind;

/// Levels that the number of a relation falls into. The scale `faction` is for factions, and `species` for species.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = RelationScaleKind)]
pub struct RelationScaleDefinition {
  /// Levels by name, such as `enemy`.
  pub levels: BTreeMap<String, RelationLevelDefinition>,
}
