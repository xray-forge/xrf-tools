use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

use xrf_game_server::GameSimulation;
use xrf_renderer_contract::{RenderLoadReport, RenderSceneId};
use xrf_streaming::StreamingPriority;

use crate::play::game_arrival_preload::GameArrivalPreload;
use crate::play::game_level_streaming_state::GameLevelStreamingState;
use crate::play::game_streamed_level::GameStreamedLevel;
use crate::render::game_view::GameView;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// A level the view keeps loaded beside the one played, its scene owned until [`Self::unload`]: how urgently it streams
/// in, the models of what comes online at its arrival read ahead, and whether it stands ready. A level kept loaded is
/// never drawn, so never reported unasked: the renderer is asked how far its scene has loaded once a frame, the answer
/// read the next, until it first stands ready.
pub(crate) struct GamePreloadedLevel {
  /// The level's name, as its preload named it.
  name: String,
  scene: RenderSceneId,
  /// Whether it was preloaded by hand, so the streaming policy never lets it go.
  is_pinned: bool,
  /// The priority last set; `None` before any.
  priority: Option<StreamingPriority>,
  arrival: GameArrivalPreload,
  is_ready: bool,
  /// The renderer's answer still to come; `None` while none was asked.
  asked: Option<Receiver<Option<RenderLoadReport>>>,
  /// When it was kept, which its readiness is logged against.
  kept: Instant,
}

impl GamePreloadedLevel {
  /// Follows level `name`, kept loaded as `scene`, by hand when `is_pinned`; not ready yet.
  pub(crate) fn new(name: &str, scene: RenderSceneId, is_pinned: bool) -> Self {
    Self {
      name: name.to_owned(),
      scene,
      is_pinned,
      priority: None,
      arrival: GameArrivalPreload::new(name),
      is_ready: false,
      asked: None,
      kept: Instant::now(),
    }
  }

  /// Returns the level's name, as its preload named it.
  pub(crate) fn get_name(&self) -> &str {
    &self.name
  }

  /// Returns the scene it is kept loaded as.
  pub(crate) fn get_scene(&self) -> RenderSceneId {
    self.scene
  }

  /// Returns whether it was preloaded by hand.
  pub(crate) fn is_pinned(&self) -> bool {
    self.is_pinned
  }

  /// Returns whether it is level `name`, named in any case.
  pub(crate) fn is_named(&self, name: &str) -> bool {
    self.name.eq_ignore_ascii_case(name)
  }

  /// Returns the level and how far it has streamed: loaded once it stood ready.
  pub(crate) fn describe(&self) -> GameStreamedLevel {
    GameStreamedLevel {
      name: self.name.clone(),
      state: match self.is_ready {
        true => GameLevelStreamingState::Loaded,
        false => GameLevelStreamingState::Loading,
      },
    }
  }

  /// Streams it in through `view` at `priority` while no viewport shows it, telling the world only of a change.
  pub(crate) fn set_priority(&mut self, view: &GameView, priority: StreamingPriority) {
    if self.priority.replace(priority) != Some(priority) {
      view.set_level_priority(self.scene, priority);
    }
  }

  /// Follows the level in `view` for the latest frame of `simulation`: the models of its arrival and its readiness.
  /// While it is the level shown, which streams at the highest priority and is listed as shown, it only forgets the
  /// arrival's models.
  pub(crate) fn follow(&mut self, view: &GameView, simulation: &GameSimulation, visuals: &GameObjectVisuals) {
    if self.is_named(simulation.get_level()) {
      self.arrival.forget();

      return;
    }

    self.arrival.follow(view, self.scene, simulation, visuals);
    self.follow_readiness(view);
  }

  /// Lets go of its scene in `view`, which the world releases unless it is shown.
  pub(crate) fn unload(self, view: &GameView) {
    view.unload_level(self.scene);
  }

  /// Reads the renderer's last answer through `view`, asking again while the level has not stood ready, and logs what
  /// it holds once it does.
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
