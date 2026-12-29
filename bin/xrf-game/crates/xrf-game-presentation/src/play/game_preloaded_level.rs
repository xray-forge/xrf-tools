use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

use xrf_game_server::GameSimulation;
use xrf_game_state::PlacementDefinitions;
use xrf_renderer_contract::{RenderLoadReport, RenderSceneId};
use xrf_streaming::StreamingPriority;

use crate::play::game_arrival_preload::GameArrivalPreload;
use crate::play::game_level_streaming_state::GameLevelStreamingState;
use crate::play::game_streamed_level::GameStreamedLevel;
use crate::render::game_view::GameView;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Level the view keeps loaded beside the played one, owning its scene until [`Self::unload`].
///
/// The renderer reports only drawn scenes unasked, so the level's progress is requested once a frame and read the next,
/// until the level is ready.
pub(crate) struct GamePreloadedLevel {
  /// Name the level was preloaded by.
  name: String,
  scene: RenderSceneId,
  /// Whether it was preloaded by hand, so the streaming policy never unloads it.
  is_pinned: bool,
  /// Priority last set; `None` before any.
  priority: Option<StreamingPriority>,
  arrival: GameArrivalPreload,
  is_ready: bool,
  /// Pending answer of the renderer; `None` while none was requested.
  asked: Option<Receiver<Option<RenderLoadReport>>>,
  /// Time it was preloaded, from which its readiness is logged.
  kept: Instant,
}

impl GamePreloadedLevel {
  /// Creates the level `name`, with `placements` of its own, loaded as `scene`, not ready yet; `is_pinned` for one
  /// preloaded by hand.
  pub(crate) fn new(
    name: String,
    placements: Arc<PlacementDefinitions>,
    scene: RenderSceneId,
    is_pinned: bool,
  ) -> Self {
    Self {
      arrival: GameArrivalPreload::new(&name, placements),
      name,
      scene,
      is_pinned,
      priority: None,
      is_ready: false,
      asked: None,
      kept: Instant::now(),
    }
  }

  /// Returns the name the level was preloaded by.
  pub(crate) fn get_name(&self) -> &str {
    &self.name
  }

  /// Returns the scene the level is loaded as.
  pub(crate) fn get_scene(&self) -> RenderSceneId {
    self.scene
  }

  /// Returns whether the level was preloaded by hand.
  pub(crate) fn is_pinned(&self) -> bool {
    self.is_pinned
  }

  /// Returns whether the level is called `name`, in any case.
  pub(crate) fn is_named(&self, name: &str) -> bool {
    self.name.eq_ignore_ascii_case(name)
  }

  /// Describes the level with its streaming state.
  pub(crate) fn describe(&self) -> GameStreamedLevel {
    GameStreamedLevel {
      name: self.name.clone(),
      state: match self.is_ready {
        true => GameLevelStreamingState::Loaded,
        false => GameLevelStreamingState::Loading,
      },
    }
  }

  /// Sets the streaming priority of the hidden level in `view`, only when it changed.
  pub(crate) fn set_priority(&mut self, view: &GameView, priority: StreamingPriority) {
    if self.priority.replace(priority) != Some(priority) {
      view.set_level_priority(self.scene, priority);
    }
  }

  /// Follows the level for the latest frame of `simulation`: its arrival's models and its readiness.
  ///
  /// Once it is the shown level, it only forgets the arrival's models.
  pub(crate) fn follow(&mut self, view: &GameView, simulation: &GameSimulation, visuals: &GameObjectVisuals) {
    if self.is_named(simulation.get_level()) {
      self.arrival.forget();

      return;
    }

    self.arrival.follow(view, self.scene, simulation, visuals);
    self.follow_readiness(view);
  }

  /// Releases its scene in `view`, which the world drops unless it is shown.
  pub(crate) fn unload(self, view: &GameView) {
    view.unload_level(self.scene);
  }

  /// Reads the renderer's last answer and requests another until the level is ready, which it logs.
  fn follow_readiness(&mut self, view: &GameView) {
    if self.is_ready {
      return;
    }

    match self.asked.as_ref().map(Receiver::try_recv) {
      Some(Err(TryRecvError::Empty)) => return,
      Some(Ok(Some(report))) if report.is_ready => {
        self.is_ready = true;

        log::info!(
          "Level '{}' is loaded and held, {} sectors and {} textures of {:.0} MiB, {:.1?} after it was kept",
          self.name,
          report.sectors_total,
          report.textures_total,
          report.texture_bytes as f64 / 1_048_576.0,
          self.kept.elapsed()
        );

        return;
      }
      Some(Ok(_)) => {}
      Some(Err(TryRecvError::Disconnected)) | None => {}
    }

    self.asked = Some(view.describe_scene_load(self.scene));
  }
}
