/// Graph level reachable from a vertex ([`crate::GameGraph::find_level_distances`]), with the path in metres to the
/// nearest edge into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameGraphLevelDistance {
  pub level: u8,
  pub distance: f32,
}
