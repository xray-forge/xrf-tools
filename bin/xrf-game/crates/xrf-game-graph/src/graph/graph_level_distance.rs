/// Level reachable from a vertex ([`crate::WorldGraph::find_level_distances`]), with the path in metres to the nearest
/// edge into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphLevelDistance {
  pub level: u8,
  pub distance: f32,
}
