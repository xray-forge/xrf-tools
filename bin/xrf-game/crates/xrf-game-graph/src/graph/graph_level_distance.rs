use crate::graph::level_id::LevelId;

/// Level reachable from a vertex ([`crate::WorldGraph::find_level_distances`]), with the path in metres to the nearest
/// edge into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphLevelDistance {
  pub level: LevelId,
  pub distance: f32,
}
