use std::sync::Arc;

use xrf_game_graph::{GameGraph, GameGraphLevelDistance};
use xrf_game_settings::GameStreamingSettings;
use xrf_game_state::GameFrame;
use xrf_spawn::GameVertexId;
use xrf_streaming::StreamingPriority;
use xrf_world::World;

use crate::play::game_level_distance::GameLevelDistance;
use crate::play::game_level_distances::GameLevelDistances;
use crate::play::game_level_streaming_band::GameLevelStreamingBand;

/// Chooses the levels to preload and their streaming priority by the player's path to their changers.
///
/// With preloading on (`GameStreamingSettings`), a level is preloaded once its changer is within the preload range, for
/// at most the nearest [`Self::MOST_PRELOADED_LEVELS`]. It is unloaded once its changer is past [`Self::UNLOAD_SCALE`]
/// times the range or nearer levels replace it.
///
/// The choice is made once per graph vertex the player is nearest to.
pub(crate) struct GameLevelStreamingPolicy {
  graph: Arc<GameGraph>,
  /// Vertex the player was nearest to at the last choice; `None` forces a new choice.
  vertex: Option<GameVertexId>,
  /// Whether levels are preloaded.
  is_preloading: bool,
  /// Longest path to a changer at which its level is preloaded, in metres.
  preload_range: f32,
}

impl GameLevelStreamingPolicy {
  /// Priority bands of the preload range, nearest first. Past the range, a level has the priority of one only kept
  /// loaded.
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
  /// Multiple of the preload range at which a level is unloaded, so walking along the range's edge does not reload it
  /// repeatedly.
  pub(crate) const UNLOAD_SCALE: f32 = 1.5;
  /// Most levels preloaded beside the played one, enough for both neighbours in a chain of levels.
  ///
  /// With three levels in use, the streaming pools, sized for two and a margin, exceed their size rather than evict
  /// (`RenderStreamingPools`).
  pub(crate) const MOST_PRELOADED_LEVELS: usize = 2;

  /// Creates the policy over `graph` with `settings`.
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

  /// Applies `settings` and chooses again on the next frame.
  pub(crate) fn set_settings(&mut self, settings: &GameStreamingSettings) {
    self.is_preloading = settings.is_preloading;
    self.preload_range = settings.preload_range as f32;
    self.vertex = None;
  }

  /// Returns the levels within reach of the player in `frame`, or `None` while the player stays nearest to the same
  /// vertex.
  ///
  /// [`Self::choose_again`] forces an answer.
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

  /// Makes the next frame choose again.
  pub(crate) fn choose_again(&mut self) {
    self.vertex = None;
  }

  /// Lists the levels of `distances` to preload, at most the nearest [`Self::MOST_PRELOADED_LEVELS`] within the range.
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

  /// Returns whether the policy keeps the preloaded level `name` under `distances`.
  ///
  /// `distances` must reach [`Self::UNLOAD_SCALE`] times the range, as [`Self::choose`] returns them.
  pub(crate) fn is_kept(&self, distances: &GameLevelDistances, name: &str) -> bool {
    self.is_preloading
      && distances
        .rank(name)
        .is_some_and(|rank| rank < Self::MOST_PRELOADED_LEVELS)
  }

  /// Returns the priority of the band that contains `distance`.
  ///
  /// A level past the range or without a path has the priority of one only kept loaded.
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
