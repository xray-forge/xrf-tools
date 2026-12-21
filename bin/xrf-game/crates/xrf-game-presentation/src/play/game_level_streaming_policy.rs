use std::sync::Arc;

use xrf_game_graph::{GameGraph, GameVertexId};
use xrf_game_state::GameFrame;
use xrf_streaming::StreamingPriority;
use xrf_world::World;

use crate::play::game_level_distances::GameLevelDistances;

/// Chooses the levels kept loaded beside the one played and how urgently each streams in, by the player's path along
/// the game graph to the nearest changer leading to each, as World Partition streams cells by their distance to a
/// streaming source: a level whose changer comes within [`Self::PRELOAD_RANGE`] is preloaded, the nearest
/// [`Self::MOST_PRELOADED_LEVELS`] at most, and let go once its changer lies past [`Self::UNLOAD_RANGE`] or nearer ones
/// take its place; nearer, sooner. The levels are chosen once for each vertex the player stands nearest, in one search.
pub(crate) struct GameLevelStreamingPolicy {
  graph: Arc<GameGraph>,
  /// The vertex the player stood nearest when levels were last chosen; `None` before, or once asked to choose again.
  vertex: Option<GameVertexId>,
}

impl GameLevelStreamingPolicy {
  /// The paths to a level's nearest changer, in meters, within which its loads take each priority, nearest first; past
  /// the farthest a level keeps the priority of one only kept loaded.
  const BANDS: [(f32, StreamingPriority); 3] = [
    (50.0, StreamingPriority::Highest),
    (150.0, StreamingPriority::High),
    (Self::PRELOAD_RANGE, StreamingPriority::Normal),
  ];
  /// The path to a level's changer within which it is preloaded: the farthest band, so it streams before the player
  /// can reach the changer at a run.
  pub(crate) const PRELOAD_RANGE: f32 = 300.0;
  /// The path past which a level preloaded is let go, 1.5 times the preload range, so a player walking at the edge of
  /// that range does not load and unload the level over and over.
  pub(crate) const UNLOAD_RANGE: f32 = 450.0;
  /// The most levels preloaded at once beside the one played, so a level of a graph joined in a chain holds both its
  /// neighbours. With the one played, three levels are then in use, which the streaming pools, sized for two levels and
  /// a margin, let pass their size rather than evict (`RenderStreamingPools`).
  pub(crate) const MOST_PRELOADED_LEVELS: usize = 2;

  pub(crate) fn new(graph: Arc<GameGraph>) -> Self {
    Self { graph, vertex: None }
  }

  /// Chooses the levels within reach of where `frame` stands the player; `Some` only once the player stands nearest
  /// another vertex than when levels were last chosen, or after [`Self::choose_again`].
  pub(crate) fn choose(&mut self, frame: &GameFrame) -> Option<GameLevelDistances> {
    let vertex: GameVertexId = self.graph.find_nearest_on_level(frame.graph_level?, frame.feet)?;

    if self.vertex.replace(vertex) == Some(vertex) {
      return None;
    }

    Some(GameLevelDistances {
      levels: self
        .graph
        .find_level_distances(vertex, Self::UNLOAD_RANGE)
        .into_iter()
        .filter_map(|(level, distance)| {
          let name: &str = &self.graph.get_levels().iter().find(|known| known.id == level)?.name;

          Some((name.to_owned(), distance))
        })
        .collect(),
    })
  }

  /// Chooses the levels afresh on the next frame, wherever the player stands.
  pub(crate) fn choose_again(&mut self) {
    self.vertex = None;
  }

  /// Lists the levels of `distances` to preload: the nearest [`Self::MOST_PRELOADED_LEVELS`] whose changers lie within
  /// [`Self::PRELOAD_RANGE`].
  pub(crate) fn list_wanted(distances: &GameLevelDistances) -> impl Iterator<Item = &str> {
    distances
      .levels
      .iter()
      .take(Self::MOST_PRELOADED_LEVELS)
      .filter(|(_, distance)| *distance <= Self::PRELOAD_RANGE)
      .map(|(name, _)| name.as_str())
  }

  /// Returns whether level `name`, preloaded, stays so by `distances`: its changer within [`Self::UNLOAD_RANGE`], and
  /// no more than [`Self::MOST_PRELOADED_LEVELS`] minus one levels nearer.
  pub(crate) fn is_kept(distances: &GameLevelDistances, name: &str) -> bool {
    distances
      .rank(name)
      .is_some_and(|rank| rank < Self::MOST_PRELOADED_LEVELS)
  }

  /// Returns the priority of the band holding `distance`, a path to a level's nearest changer; the priority of a level
  /// only kept loaded past every band or with no path.
  pub(crate) fn prioritize(distance: Option<f32>) -> StreamingPriority {
    distance
      .and_then(|distance| Self::BANDS.iter().find(|(within, _)| distance <= *within))
      .map_or(World::RESIDENT_PRIORITY, |(_, priority)| *priority)
  }
}
