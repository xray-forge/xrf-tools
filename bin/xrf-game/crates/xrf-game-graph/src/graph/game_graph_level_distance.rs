/// A graph level in reach of a vertex (`GameGraph::find_level_distances`): its id and the path in meters to the nearest
/// edge leading into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameGraphLevelDistance {
  pub level: u8,
  pub distance: f32,
}
