use std::sync::Arc;
use std::task::Waker;

use rayon::ThreadPool;
use xrf_error::XrfResult;
use xrf_game_developer::{DeveloperLoading, DeveloperPicture};
use xrf_game_settings::GameSettings;

use crate::input::game_look::GameLook;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_loading::GameLoading;
use crate::load::game_opened::GameOpened;
use crate::load::game_opening::GameOpening;
use crate::render::game_view::GameView;
use crate::run::game_flow_stage::GameFlowStage;
use crate::run::game_running::GameRunning;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_session::GameSession;
use crate::view::game_viewpoint::GameViewpoint;

/// What the main thread runs between the window's frames: a load while one runs (its view drawn over the window, the
/// player held, the game opening on a thread of its own and then running under the view while its level streams), and
/// the game played once the load is done. The main thread never waits on a load; it draws its view each frame.
// todo: a menu to show with no game, once the game has one: the flow's Menu stage holds nothing yet.
pub(crate) struct GameFlow {
  loading: Option<GameLoading>,
  opening: Option<GameOpening>,
  running: Option<GameRunning>,
  /// What the view follows, the actor's look with it, whichever game runs.
  viewpoint: Arc<GameViewpoint>,
  /// The load's view as it stood when the flow last moved on, none once the load gave way.
  loading_view: Option<DeveloperLoading>,
  /// The load's picture, from its arrival until the layer drawing the loading view takes it.
  loading_picture: Option<DeveloperPicture>,
  /// How the load's thread and the game's loop wake the main thread to what they bring it.
  waker: Waker,
}

impl GameFlow {
  /// Starts loading what `request` asks, its reads on `pool` and its stages reported to `progress`, which the loading
  /// view shows; the load's thread, and the game's loop after it, wake the main thread through `waker`.
  ///
  /// # Errors
  ///
  /// Returns why the load's thread cannot be started.
  pub(crate) fn launch(
    request: &GameLoadRequest,
    pool: Arc<ThreadPool>,
    progress: Arc<GameLoadProgress>,
    waker: Waker,
  ) -> XrfResult<Self> {
    Ok(Self {
      loading: Some(GameLoading::new(&request.level, Arc::clone(&progress))),
      opening: Some(GameOpening::start(request.clone(), pool, progress, waker.clone())?),
      running: None,
      viewpoint: Arc::new(GameViewpoint::default()),
      loading_view: None,
      loading_picture: None,
      waker,
    })
  }

  /// The load's view to draw this frame, none while no load covers the level.
  pub(crate) fn get_loading_view(&self) -> Option<&DeveloperLoading> {
    self.loading_view.as_ref()
  }

  /// The picture the loading view shows, once after it arrived.
  pub(crate) fn take_loading_picture(&mut self) -> Option<DeveloperPicture> {
    self.loading_picture.take()
  }

  /// Which way the actor looks.
  pub(crate) fn get_look(&self) -> &Arc<GameLook> {
    self.viewpoint.get_look()
  }

  /// What the view follows.
  pub(crate) fn get_viewpoint(&self) -> &Arc<GameViewpoint> {
    &self.viewpoint
  }

  /// While the game replays a recorded session, faces the look where the session faced the player, so the actor's view
  /// shows what was recorded whatever the mouse does, and the player takes over at the replay's end facing as it left
  /// them. A free camera flies apart from it.
  pub(crate) fn follow_replay(&self) {
    if let Some(heading) = self.running.as_ref().and_then(GameRunning::get_replayed_heading) {
      self.get_look().face(heading);
    }
  }

  pub(crate) fn get_stage(&self) -> GameFlowStage {
    match (&self.loading, &self.running) {
      (Some(_), _) => GameFlowStage::Loading,
      (None, Some(_)) => GameFlowStage::Playing,
      (None, None) => GameFlowStage::Menu,
    }
  }

  /// The game running, under the loading view or played; none while it opens.
  pub(crate) fn get_running(&self) -> Option<&GameRunning> {
    self.running.as_ref()
  }

  pub(crate) fn get_running_mut(&mut self) -> Option<&mut GameRunning> {
    self.running.as_mut()
  }

  /// Moves the load on a frame: what the opening told taken (its picture kept for the loading view, its game started
  /// and shown in `view` with the run's `settings` as they stand: its keys bound, its volumes set), the renderer's
  /// stages followed and the load's view kept to draw; once every stage ended, the game is played.
  ///
  /// # Errors
  ///
  /// Returns why the game did not open, or its loop did not start.
  pub(crate) fn advance(&mut self, view: &GameView, settings: &GameSettings) -> XrfResult<()> {
    let opened: Vec<GameOpened> = self.opening.as_ref().map(GameOpening::take).unwrap_or_default();

    for event in opened {
      match event {
        GameOpened::Picture(picture) => self.loading_picture = Some(picture),
        GameOpened::Session(session) => {
          let mut session: GameSession = (*session)?;

          // The loop wakes the main thread to each frame it publishes, rather than be looked at.
          session.loop_session.waker = Some(self.waker.clone());
          self.opening = None;
          self.running = Some(GameRunning::start(session, view, &self.viewpoint, settings)?);
        }
      }
    }

    self.loading_view = self.loading.as_mut().and_then(|loading| loading.update(view));

    // Done, or its wait ran out: the view gives way, to the game, or to none until a slow game opens.
    if self.loading_view.is_none() {
      self.loading = None;
    }

    Ok(())
  }
}
