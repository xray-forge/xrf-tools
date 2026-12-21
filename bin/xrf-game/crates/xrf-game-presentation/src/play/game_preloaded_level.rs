use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

use xrf_game_graph::GameGraph;
use xrf_game_server::GameSimulation;
use xrf_renderer_contract::RenderLoadReport;

use crate::play::game_arrival_preload::GameArrivalPreload;
use crate::play::game_level_streaming_policy::GameLevelStreamingPolicy;
use crate::play::game_level_streaming_state::GameLevelStreamingState;
use crate::play::game_streamed_level::GameStreamedLevel;
use crate::render::game_view::GameView;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// The level the view keeps preloaded beside the one played, followed each frame while another is shown: how urgently
/// it streams in by the player's way there, the models of what comes online at its arrival read ahead, and whether it
/// stands ready. A level preloaded is never drawn, so never reported unasked: the renderer is asked how far its scene
/// has loaded once a frame, the answer read the next, until it first stands ready.
pub(crate) struct GamePreloadedLevel {
  /// The level's name, as the preload named it.
  name: String,
  streaming: GameLevelStreamingPolicy,
  arrival: GameArrivalPreload,
  is_ready: bool,
  /// The renderer's answer still to come; `None` while none was asked.
  asked: Option<Receiver<Option<RenderLoadReport>>>,
}

impl GamePreloadedLevel {
  /// Follows level `name` of `graph`, just preloaded, not ready yet.
  pub(crate) fn new(name: &str, graph: Arc<GameGraph>) -> Self {
    Self {
      name: name.to_owned(),
      streaming: GameLevelStreamingPolicy::new(graph, name),
      arrival: GameArrivalPreload::new(name),
      is_ready: false,
      asked: None,
    }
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

  /// Follows the level in `view` for where the latest frame of `simulation` stands the player: its priority, the
  /// models of its arrival and its readiness. Nothing but forgetting the arrival's models is done while it is the
  /// level shown, which streams at the highest priority and is listed as shown.
  pub(crate) fn follow(&mut self, view: &GameView, simulation: &GameSimulation, visuals: &GameObjectVisuals) {
    if self.is_named(simulation.get_level()) {
      self.arrival.forget();

      return;
    }

    if let Some(frame) = simulation.get_latest()
      && let Some(priority) = self.streaming.choose(&frame.state)
    {
      view.set_preload_priority(priority);
    }

    self.arrival.follow(view, simulation, visuals);
    self.follow_readiness(view);
  }

  /// Reads the renderer's last answer through `view`, asking again while the level has not stood ready.
  fn follow_readiness(&mut self, view: &GameView) {
    if self.is_ready {
      return;
    }

    match self.asked.as_ref().map(Receiver::try_recv) {
      Some(Err(TryRecvError::Empty)) => return,
      Some(Ok(report)) => self.is_ready = report.is_some_and(|report| report.is_ready),
      Some(Err(TryRecvError::Disconnected)) | None => {}
    }

    self.asked = (!self.is_ready).then(|| view.describe_preloaded_load()).flatten();
  }
}
