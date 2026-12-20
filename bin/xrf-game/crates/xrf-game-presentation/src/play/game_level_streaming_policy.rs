use std::sync::Arc;

use xrf_game_graph::{GameGraph, GameVertexId};
use xrf_game_state::GameFrame;
use xrf_streaming::StreamingPriority;
use xrf_world::World;

/// Sets how urgently the level kept loaded beside the one played streams in, by the player's path along the game graph
/// to the nearest level changer leading there: nearer, sooner. Past the farthest band the level keeps the priority of
/// one only kept loaded.
pub(crate) struct GameLevelStreamingPolicy {
  graph: Arc<GameGraph>,
  /// Graph level of the level kept loaded; `None` with none, or one off the graph.
  target: Option<u8>,
  /// The player's vertex and the priority last chosen for it, so a path is searched again only once the player moved
  /// to another vertex.
  chosen: Option<(GameVertexId, StreamingPriority)>,
}

impl GameLevelStreamingPolicy {
  /// The paths to the level's nearest changer, in meters, within which its loads take each priority, nearest first.
  const BANDS: [(f32, StreamingPriority); 3] = [
    (50.0, StreamingPriority::Highest),
    (150.0, StreamingPriority::High),
    (300.0, StreamingPriority::Normal),
  ];

  pub(crate) fn new(graph: Arc<GameGraph>) -> Self {
    Self {
      graph,
      target: None,
      chosen: None,
    }
  }

  /// Follows level `name`, now kept loaded, choosing its priority afresh.
  pub(crate) fn set_level(&mut self, name: &str) {
    self.target = self.graph.find_level(name).map(|level| level.id);
    self.chosen = None;
  }

  /// Chooses the kept level's priority for where `frame` stands the player; `Some` only when it changed.
  pub(crate) fn choose(&mut self, frame: &GameFrame) -> Option<StreamingPriority> {
    let target: u8 = self.target?;
    let vertex: GameVertexId = self.graph.find_nearest_on_level(frame.graph_level?, frame.feet)?;

    if self.chosen.is_some_and(|(chosen, _)| chosen == vertex) {
      return None;
    }

    let (farthest, _) = Self::BANDS[Self::BANDS.len() - 1];
    let priority: StreamingPriority = Self::prioritize(self.graph.find_level_distance(vertex, target, farthest));
    let before: Option<StreamingPriority> = self.chosen.replace((vertex, priority)).map(|(_, before)| before);

    (before != Some(priority)).then_some(priority)
  }

  /// Returns the priority of the band holding `distance`, a path to the level's nearest changer; the priority of a
  /// level only kept loaded past every band or with no path.
  pub(crate) fn prioritize(distance: Option<f32>) -> StreamingPriority {
    distance
      .and_then(|distance| Self::BANDS.iter().find(|(within, _)| distance <= *within))
      .map_or(World::RESIDENT_PRIORITY, |(_, priority)| *priority)
  }
}
