use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_overlay::OverlayLoading;
use xrf_game_server::{GameLoadId, GameLoadProgress, GameLoadStageState};
use xrf_logging::ProcessStart;
use xrf_renderer_contract::{RenderLoadDurations, RenderLoadReport};

use crate::load::game_loading_cut::GameLoadingCut;
use crate::load::game_loading_end::GameLoadingEnd;
use crate::render::game_view::GameView;

/// One load of the server's as play shows it: its progress and the view's own stages, with the loading view over the
/// level until every stage ends and player input held. The main thread holds one per load (new game, saved game, a save
/// put in place or level travel), releasing the server's hold of it once it ends, and follows the view's stages here
/// after the server's: the renderer's first frame and streaming, which ends once the level is ready and the view drew
/// the load's own cut whole (`GameLoadingCut`, `RenderSettleReport`), so the level shows no frame of the place before.
/// While the view is hidden, no frame is drawn to settle it, and nobody sees one: the load ends once the level is ready
/// and its cut declared, and the first frame drawn after is a cut.
pub(crate) struct GameLoading {
  /// The server's load shown, whose hold is released once the view ends.
  load: GameLoadId,
  /// What loads, as the view and the log name it: a spawn, a level or a save.
  name: String,
  /// The simulation's stages, reported from the load's threads.
  progress: Arc<GameLoadProgress>,
  /// The renderer's start until it first draws, for a load begun before it drew.
  renderer: Option<GameLoadStageState>,
  /// The level's sectors and textures uploaded until all settle.
  streaming: GameLoadStageState,
  started: Instant,
  /// When the level first stood with every part resident, after which the view still draws its caches whole.
  resident_at: Option<Instant>,
  /// The cut it waits for the view to draw whole.
  cut: GameLoadingCut,
  /// Whether it waits for the level it loads to be entered (`enter_level`), not following the view, which still shows
  /// the level before.
  is_awaiting_level: bool,
}

impl GameLoading {
  /// Maximum loading view time, so a renderer that never settles still leaves a playable level.
  const WAIT: Duration = Duration::from_secs(60);
  /// The renderer stage's title.
  const RENDERER: &str = "Starting the renderer";
  /// The streaming stage's title.
  const STREAMING: &str = "Streaming the level";

  /// Creates the view of the server's `load` named `name`, of a level shown anew, begun at `started` and following
  /// `progress`.
  pub(crate) fn new(load: GameLoadId, name: String, progress: Arc<GameLoadProgress>, started: Instant) -> Self {
    Self {
      load,
      name,
      progress,
      renderer: None,
      streaming: GameLoadStageState::default(),
      started,
      resident_at: None,
      cut: GameLoadingCut::Scene,
      is_awaiting_level: false,
    }
  }

  /// Times the renderer's start from the load's, for one begun before the renderer drew.
  pub(crate) fn with_renderer(mut self) -> Self {
    self.renderer = Some(GameLoadStageState::begun_at(self.started));
    self
  }

  /// Ends once the cut declared for a save put in place settles, the first restore's numbered past `before`.
  pub(crate) fn with_restore_after(mut self, before: u64) -> Self {
    self.cut = GameLoadingCut::Restore { before };
    self
  }

  /// Waits for the level it loads to be entered (`enter_level`) before it follows the view, which shows the level
  /// before while a level change reads.
  pub(crate) fn awaiting_level(mut self) -> Self {
    self.is_awaiting_level = true;
    self
  }

  /// Follows the view from now, which shows the level loaded.
  pub(crate) fn enter_level(&mut self) {
    self.is_awaiting_level = false;
  }

  /// Returns the server's load shown.
  pub(crate) fn get_load(&self) -> GameLoadId {
    self.load
  }

  /// Follows the view's own stages from `view`, unless it awaits its level, and returns the loading view,
  /// `restored` being the camera manager's latest restore cut; `None`, logged, once done or timed out.
  pub(crate) fn update(&mut self, view: &GameView, restored: u64) -> Option<OverlayLoading> {
    if self.is_awaiting_level {
      return Some(self.describe(None));
    }

    if view.count_drawn() > 0
      && let Some(renderer) = &mut self.renderer
    {
      renderer.finish(Self::RENDERER);
    }

    if let Some(load) = view.get_load() {
      self.advance_streaming(&load);

      if load.is_ready {
        self.resident_at.get_or_insert_with(Instant::now);
      }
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
        "Game '{}' loaded in {:.1?}, {:.1?} after launch, its view settled {} after the level stood all resident; the \
         level's parts done after it began opening: {}",
        self.name,
        self.started.elapsed(),
        ProcessStart::get_uptime(),
        self.resident_at.map_or_else(
          || String::from("never"),
          |resident| format!("{:.1?}", resident.elapsed())
        ),
        view
          .get_load()
          .map_or_else(|| String::from("not reported"), |load| Self::describe_parts(&load))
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

  /// Describes when each of `load`'s parts finished and how much it streamed, so a load's log shows which part held it
  /// longest.
  fn describe_parts(load: &RenderLoadReport) -> String {
    let durations: RenderLoadDurations = load.durations;
    let parts: String = [
      ("sectors", durations.sectors),
      ("spawn", durations.spawn),
      ("grass", durations.grass),
      ("lights", durations.lights),
      ("particles", durations.particles),
      ("all resident", durations.ready),
    ]
    .iter()
    .map(|(part, done)| match done {
      Some(done) => format!("{part} {done:.1?}"),
      None => format!("{part} not done"),
    })
    .collect::<Vec<String>>()
    .join(", ");

    format!(
      "{parts}; {} sectors of {:.1} MB, {} models, {} textures of {:.1} MB",
      load.sectors_total,
      load.bytes as f64 / 1_048_576.0,
      load.models_total,
      load.textures_total,
      load.texture_bytes as f64 / 1_048_576.0
    )
  }
}
