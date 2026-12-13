use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_overlay::OverlayLoading;
use xrf_logging::ProcessStart;
use xrf_renderer_contract::RenderLoadReport;

use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_loading_cut::GameLoadingCut;
use crate::load::game_loading_end::GameLoadingEnd;
use crate::render::game_view::GameView;

/// One level load as play shows it: shared progress and the loading view over the level until every stage ends, with
/// player input held. The main thread holds one per load (new game, saved game, a save put in place or level travel)
/// and follows the view-only stages here: the renderer's first frame and streaming, which ends once the level is ready
/// and the view drew the load's own cut whole (`GameLoadingCut`, `RenderSettleReport`), so the level shows no frame of
/// the place before. While the view is hidden, no frame is drawn to settle it, and nobody sees one: the load ends once
/// the level is ready and its cut declared, and the first frame drawn after is a cut.
pub(crate) struct GameLoading {
  /// What loads, as the view and the log name it: a new game's spawn.
  name: String,
  progress: Arc<GameLoadProgress>,
  started: Instant,
  /// The cut it waits for the view to draw whole.
  cut: GameLoadingCut,
}

impl GameLoading {
  /// Maximum loading view time, so a renderer that never settles still leaves a playable level.
  const WAIT: Duration = Duration::from_secs(60);

  /// Creates the load named `name` of a level shown anew, reporting to `progress`.
  pub(crate) fn new(name: &str, progress: Arc<GameLoadProgress>) -> Self {
    Self::waiting(name, progress, GameLoadingCut::Scene)
  }

  /// Creates the load of save `name` put in place over the level shown, reporting to `progress`, ending once the cut
  /// declared for it, the first restore's numbered past `before`, settles.
  pub(crate) fn restoring(name: &str, progress: Arc<GameLoadProgress>, before: u64) -> Self {
    Self::waiting(name, progress, GameLoadingCut::Restore { before })
  }

  fn waiting(name: &str, progress: Arc<GameLoadProgress>, cut: GameLoadingCut) -> Self {
    Self {
      name: name.to_owned(),
      progress,
      started: Instant::now(),
      cut,
    }
  }

  /// Follows renderer stages from `view` and returns the loading view, `restored` being the camera manager's latest
  /// restore cut; `None`, logged, once done or timed out.
  pub(crate) fn update(&mut self, view: &GameView, restored: u64) -> Option<OverlayLoading> {
    if view.count_drawn() > 0 {
      self.progress.finish(GameLoadStage::Renderer);
    }

    if let Some(load) = view.get_load() {
      self
        .progress
        .advance(GameLoadStage::Streaming, Self::get_streamed(&load));
    }

    match self.cut.find_end(view.is_ready(), view.get_settle(), restored) {
      Some(GameLoadingEnd::Settled) => self.progress.finish(GameLoadStage::Streaming),
      Some(GameLoadingEnd::Unseen) => {
        log::info!(
          "Game '{}' is ready while its window draws nothing: the loading view ends without a drawn frame",
          self.name
        );
        self.progress.finish(GameLoadStage::Streaming);
      }
      None => {}
    }

    if self.progress.is_done() {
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
        self.progress.list_running()
      );

      return None;
    }

    Some(self.describe(view.get_load()))
  }

  /// Describes the loading view: overall progress and running stages, with streaming counts.
  pub(crate) fn describe(&self, load: Option<RenderLoadReport>) -> OverlayLoading {
    let running: Vec<String> = self
      .progress
      .list_running()
      .into_iter()
      .map(|stage| match load {
        Some(load) if stage == GameLoadStage::Streaming => format!(
          "{}: sectors {} of {}, textures {} of {}",
          stage.get_title(),
          load.sectors,
          load.sectors_total,
          load.textures,
          load.textures_total
        ),
        _ => String::from(stage.get_title()),
      })
      .collect();

    OverlayLoading {
      title: format!("Loading {}", self.name),
      progress: self.progress.get_progress(),
      detail: running.join(" · "),
    }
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
