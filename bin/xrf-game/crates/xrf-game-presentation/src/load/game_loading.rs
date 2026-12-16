use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_overlay::OverlayLoading;
use xrf_game_server::{GameLoadProgress, GameLoadStageState};
use xrf_logging::ProcessStart;
use xrf_renderer_contract::RenderLoadReport;

use crate::load::game_loading_cut::GameLoadingCut;
use crate::load::game_loading_end::GameLoadingEnd;
use crate::render::game_view::GameView;

/// One level load as play shows it: the server's progress and the view's own stages, with the loading view over the
/// level until every stage ends and player input held. The main thread holds one per load (new game, saved game, a
/// save put in place or level travel) and follows the view's stages here after the server's: the renderer's first
/// frame and streaming, which ends once the level is ready and the view drew the load's own cut whole
/// (`GameLoadingCut`, `RenderSettleReport`), so the level shows no frame of the place before. While the view is hidden,
/// no frame is drawn to settle it, and nobody sees one: the load ends once the level is ready and its cut declared, and
/// the first frame drawn after is a cut.
pub(crate) struct GameLoading {
  /// What loads, as the view and the log name it: a new game's spawn.
  name: String,
  /// The simulation's stages, reported from the load's threads.
  progress: Arc<GameLoadProgress>,
  /// The renderer's start until it first draws, for a load begun before it drew.
  renderer: Option<GameLoadStageState>,
  /// The level's sectors and textures uploaded until all settle.
  streaming: GameLoadStageState,
  started: Instant,
  /// The cut it waits for the view to draw whole.
  cut: GameLoadingCut,
}

impl GameLoading {
  /// Maximum loading view time, so a renderer that never settles still leaves a playable level.
  const WAIT: Duration = Duration::from_secs(60);
  /// The renderer stage's title.
  const RENDERER: &str = "Starting the renderer";
  /// The streaming stage's title.
  const STREAMING: &str = "Streaming the level";

  /// Creates the load named `name` of a level shown anew, begun at `started`, following `progress`, and timing the
  /// renderer's start from then while `is_renderer_starting`.
  pub(crate) fn new(name: &str, progress: Arc<GameLoadProgress>, started: Instant, is_renderer_starting: bool) -> Self {
    Self::waiting(
      name,
      progress,
      started,
      is_renderer_starting.then(|| GameLoadStageState::begun_at(started)),
      GameLoadingCut::Scene,
    )
  }

  /// Creates the load of save `name` put in place over the level shown from now, following `progress`, ending once the
  /// cut declared for it, the first restore's numbered past `before`, settles.
  pub(crate) fn restoring(name: &str, progress: Arc<GameLoadProgress>, before: u64) -> Self {
    Self::waiting(name, progress, Instant::now(), None, GameLoadingCut::Restore { before })
  }

  fn waiting(
    name: &str,
    progress: Arc<GameLoadProgress>,
    started: Instant,
    renderer: Option<GameLoadStageState>,
    cut: GameLoadingCut,
  ) -> Self {
    Self {
      name: name.to_owned(),
      progress,
      renderer,
      streaming: GameLoadStageState::default(),
      started,
      cut,
    }
  }

  /// Follows the view's own stages from `view` and returns the loading view, `restored` being the camera manager's latest
  /// restore cut; `None`, logged, once done or timed out.
  pub(crate) fn update(&mut self, view: &GameView, restored: u64) -> Option<OverlayLoading> {
    if view.count_drawn() > 0
      && let Some(renderer) = &mut self.renderer
    {
      renderer.finish(Self::RENDERER);
    }

    if let Some(load) = view.get_load() {
      self.advance_streaming(&load);
    }

    match self.cut.find_end(view.is_ready(), view.get_settle(), restored) {
      Some(GameLoadingEnd::Settled) => self.streaming.finish(Self::STREAMING),
      Some(GameLoadingEnd::Unseen) => {
        log::info!(
          "Game '{}' is ready while its window draws nothing: the loading view ends without a drawn frame",
          self.name
        );
        self.streaming.finish(Self::STREAMING);
      }
      None => {}
    }

    if self.is_done() {
      log::info!(
        "Game '{}' loaded in {:.1?}, {:.1?} after launch",
        self.name,
        self.started.elapsed(),
        ProcessStart::get_uptime()
      );

      return None;
    }

    if self.started.elapsed() > Self::WAIT {
      log::warn!(
        "Game '{}' not loaded after {:?}, still {:?}; the loading view gives way",
        self.name,
        Self::WAIT,
        self.list_running(None)
      );

      return None;
    }

    Some(self.describe(view.get_load()))
  }

  /// Sets streaming to `load`'s sectors and textures uploaded, beginning it if needed.
  pub(crate) fn advance_streaming(&mut self, load: &RenderLoadReport) {
    self.streaming.advance(Self::get_streamed(load));
  }

  /// Describes the loading view: overall progress and running stages, with streaming counts.
  pub(crate) fn describe(&self, load: Option<RenderLoadReport>) -> OverlayLoading {
    OverlayLoading {
      title: format!("Loading {}", self.name),
      progress: self.get_progress(),
      detail: self.list_running(load).join(" · "),
    }
  }

  /// Returns whether the server's stages and the view's own ended.
  fn is_done(&self) -> bool {
    self.progress.is_done() && self.renderer.is_none_or(|renderer| renderer.is_ended()) && self.streaming.is_ended()
  }

  /// Returns overall progress from 0 to 1, the server's stages and the view's own each an equal share.
  fn get_progress(&self) -> f32 {
    let mut shares: Vec<f32> = self.progress.list_shares();

    shares.extend(self.renderer.iter().map(GameLoadStageState::get_share));
    shares.push(self.streaming.get_share());

    shares.iter().sum::<f32>() / shares.len() as f32
  }

  /// Lists the titles of running stages in load order, the server's before the view's own, streaming with `load`'s
  /// counts when given.
  fn list_running(&self, load: Option<RenderLoadReport>) -> Vec<String> {
    let mut running: Vec<String> = self
      .progress
      .list_running()
      .into_iter()
      .map(|stage| String::from(stage.get_title()))
      .collect();

    if self.renderer.is_some_and(|renderer| renderer.is_running()) {
      running.push(String::from(Self::RENDERER));
    }

    if self.streaming.is_running() {
      running.push(match load {
        Some(load) => format!(
          "{}: sectors {} of {}, textures {} of {}",
          Self::STREAMING,
          load.sectors,
          load.sectors_total,
          load.textures,
          load.textures_total
        ),
        None => String::from(Self::STREAMING),
      });
    }

    running
  }

  /// Returns streaming progress over sectors and textures together.
  fn get_streamed(load: &RenderLoadReport) -> f32 {
    let total: u32 = load.sectors_total + load.textures_total;

    if total == 0 {
      return 0.0;
    }

    (load.sectors + load.textures) as f32 / total as f32
  }
}
