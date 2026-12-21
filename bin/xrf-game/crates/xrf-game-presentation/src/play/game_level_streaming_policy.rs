use std::sync::Arc;

use xrf_game_graph::{GameGraph, GameGraphLevelDistance, GameVertexId};
use xrf_game_settings::GameStreamingSettings;
use xrf_game_state::GameFrame;
use xrf_streaming::StreamingPriority;
use xrf_world::World;

use crate::play::game_level_distance::GameLevelDistance;
use crate::play::game_level_distances::GameLevelDistances;
use crate::play::game_level_streaming_band::GameLevelStreamingBand;

/// Chooses the levels kept loaded beside the one played and how urgently each streams in, by the player's path along
/// the game graph to the nearest changer leading to each, as World Partition streams cells by their distance to a
/// streaming source. With preloading on (`GameStreamingSettings`), a level whose changer comes within the preload range
/// is preloaded, the nearest [`Self::MOST_PRELOADED_LEVELS`] at most, and let go once its changer lies past
/// [`Self::UNLOAD_SCALE`] times the range or nearer ones take its place; off, it preloads none and lets go of those it
/// did. Nearer, sooner. The levels are chosen once for each vertex the player stands nearest, in one search.
pub(crate) struct GameLevelStreamingPolicy {
  graph: Arc<GameGraph>,
  /// The vertex the player stood nearest when levels were last chosen; `None` before, or once asked to choose again.
  vertex: Option<GameVertexId>,
  /// Whether levels are preloaded by the player's path to their changers.
  is_preloading: bool,
  /// Meters of path to a level's changer within which it is preloaded.
  preload_range: f32,
}

impl GameLevelStreamingPolicy {
  /// The shares of the preload range within which a level's loads take each priority, nearest first; past the range a
  /// level keeps the priority of one only kept loaded.
  const BANDS: [GameLevelStreamingBand; 3] = [
    GameLevelStreamingBand {
      share: 1.0 / 6.0,
      priority: StreamingPriority::Highest,
    },
    GameLevelStreamingBand {
      share: 0.5,
      priority: StreamingPriority::High,
    },
    GameLevelStreamingBand {
      share: 1.0,
      priority: StreamingPriority::Normal,
    },
  ];
  /// How many times the preload range a level's changer may lie before the level is let go, so a player walking at
  /// the edge of the range does not load and unload the level over and over.
  pub(crate) const UNLOAD_SCALE: f32 = 1.5;
  /// The most levels preloaded at once beside the one played, so a level of a graph joined in a chain holds both its
  /// neighbours. With the one played, three levels are then in use, which the streaming pools, sized for two levels and
  /// a margin, let pass their size rather than evict (`RenderStreamingPools`).
  pub(crate) const MOST_PRELOADED_LEVELS: usize = 2;

  /// Chooses levels over `graph` as `settings` say.
  pub(crate) fn new(graph: Arc<GameGraph>, settings: &GameStreamingSettings) -> Self {
    let mut policy: Self = Self {
      graph,
      vertex: None,
      is_preloading: false,
      preload_range: 0.0,
    };

    policy.set_settings(settings);

    policy
  }

  /// Chooses levels as `settings` say from the next frame, wherever the player stands.
  pub(crate) fn set_settings(&mut self, settings: &GameStreamingSettings) {
    self.is_preloading = settings.is_preloading;
    self.preload_range = settings.preload_range as f32;
    self.vertex = None;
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
        .find_level_distances(vertex, self.preload_range * Self::UNLOAD_SCALE)
        .into_iter()
        .filter_map(|GameGraphLevelDistance { level, distance }| {
          let name: &str = &self.graph.get_levels().iter().find(|known| known.id == level)?.name;

          Some(GameLevelDistance {
            name: name.to_owned(),
            distance,
          })
        })
        .collect(),
    })
  }

  /// Chooses the levels afresh on the next frame, wherever the player stands.
  pub(crate) fn choose_again(&mut self) {
    self.vertex = None;
  }

  /// Lists the levels of `distances` to preload: with preloading on, the nearest [`Self::MOST_PRELOADED_LEVELS`] whose
  /// changers lie within the preload range.
  pub(crate) fn list_wanted<'d>(&self, distances: &'d GameLevelDistances) -> impl Iterator<Item = &'d str> {
    let range: f32 = self.preload_range;

    distances
      .levels
      .iter()
      .take(if self.is_preloading {
        Self::MOST_PRELOADED_LEVELS
      } else {
        0
      })
      .filter(move |level| level.distance <= range)
      .map(|level| level.name.as_str())
  }

  /// Returns whether level `name`, preloaded by the policy, stays so by `distances`: preloading on, its changer within
  /// [`Self::UNLOAD_SCALE`] times the range, and no more than [`Self::MOST_PRELOADED_LEVELS`] minus one levels nearer.
  pub(crate) fn is_kept(&self, distances: &GameLevelDistances, name: &str) -> bool {
    self.is_preloading
      && distances
        .rank(name)
        .is_some_and(|rank| rank < Self::MOST_PRELOADED_LEVELS)
  }

  /// Returns the priority of the band holding `distance`, a path to a level's nearest changer; the priority of a level
  /// only kept loaded past the preload range or with no path.
  pub(crate) fn prioritize(&self, distance: Option<f32>) -> StreamingPriority {
    distance
      .and_then(|distance| {
        Self::BANDS
          .iter()
          .find(|band| distance <= band.share * self.preload_range)
      })
      .map_or(World::RESIDENT_PRIORITY, |band| band.priority)
  }
}
