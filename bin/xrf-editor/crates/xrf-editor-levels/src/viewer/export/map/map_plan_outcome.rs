use serde::Serialize;
use xrf_level_map_renderer::{LevelMapPlan, LevelMapRequest, LevelMapSupersampling};

/// Plan of a level map, with the supersampling of its size, which a request that describes no map has too.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapPlanOutcome {
  /// Plan of the map, absent for a request that describes none.
  pub plan: Option<LevelMapPlan>,
  /// Supersampling factor requested, or the default of the size.
  pub supersampling: u32,
  /// Factors that every GPU can draw at the size, lowest first.
  pub supersamplings: Vec<u32>,
}

impl MapPlanOutcome {
  pub(crate) fn new(map: &LevelMapRequest) -> Self {
    let supersampling: LevelMapSupersampling = LevelMapSupersampling::of_size(map.long_side);

    Self {
      plan: map.plan().ok(),
      supersampling: map.supersampling.unwrap_or(supersampling.get_default()),
      supersamplings: supersampling.list(),
    }
  }
}
