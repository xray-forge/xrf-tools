use std::sync::Arc;
use std::task::Waker;

use rayon::ThreadPool;
use xrf_error::XrfResult;
use xrf_game_developer::{DeveloperImage, DeveloperLoading};
use xrf_game_settings::GameSettings;

use crate::input::game_control_rotation::GameControlRotation;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_loading::GameLoading;
use crate::load::game_opened::GameOpened;
use crate::load::game_opening::GameOpening;
use crate::render::game_view::GameView;
use crate::run::game_flow_stage::GameFlowStage;
use crate::run::game_running::GameRunning;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_session::GameSession;
use crate::view::game_camera_manager::GameCameraManager;

/// Main thread flow between window frames: a load while one runs, drawing its view over the window with the player held
/// while the game opens on its own thread and its level streams, then the game played. The main thread never waits on a
/// load and draws its view every frame.
// todo: a menu to show with no game, once the game has one: the flow's Menu stage holds nothing yet.
pub(crate) struct GameFlow {
  loading: Option<GameLoading>,
  opening: Option<GameOpening>,
  running: Option<GameRunning>,
  /// Camera manager: view target and actor control rotation, whichever game runs.
  camera_manager: Arc<GameCameraManager>,
  /// Loading view at the last flow advance; `None` once the load gave way.
  loading_view: Option<DeveloperLoading>,
  /// Load picture from its arrival until the loading view layer takes it.
  loading_picture: Option<DeveloperImage>,
  /// Waker the load thread and game loop use to wake the main thread.
  waker: Waker,
}

impl GameFlow {
  /// Starts loading `request` with reads on `pool` and stages reported to `progress` for the loading view. The load
  /// thread, and later the game loop, wake the main thread through `waker`.
  ///
  /// # Errors
  ///
  /// Returns an error when the load thread cannot be started.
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
      camera_manager: Arc::new(GameCameraManager::default()),
      loading_view: None,
      loading_picture: None,
      waker,
    })
  }

  /// Returns the loading view to draw this frame; `None` while no load covers the level.
  pub(crate) fn get_loading_view(&self) -> Option<&DeveloperLoading> {
    self.loading_view.as_ref()
  }

  /// Takes the loading view picture once after it arrived.
  pub(crate) fn take_loading_picture(&mut self) -> Option<DeveloperImage> {
    self.loading_picture.take()
  }

  /// Returns the actor control rotation.
  pub(crate) fn get_control_rotation(&self) -> &Arc<GameControlRotation> {
    self.camera_manager.get_control_rotation()
  }

  /// Returns the view target.
  pub(crate) fn get_camera_manager(&self) -> &Arc<GameCameraManager> {
    &self.camera_manager
  }

  /// Faces the control rotation where a replayed session faced the player, so the actor view shows the recording
  /// whatever the mouse does, and the player takes over facing that way at its end. A free camera flies independently.
  pub(crate) fn follow_replay(&self) {
    if let Some(heading) = self.running.as_ref().and_then(GameRunning::get_replayed_heading) {
      self.get_control_rotation().face(heading);
    }
  }

  pub(crate) fn get_stage(&self) -> GameFlowStage {
    match (&self.loading, &self.running) {
      (Some(_), _) => GameFlowStage::Loading,
      (None, Some(_)) => GameFlowStage::Playing,
      (None, None) => GameFlowStage::Menu,
    }
  }

  /// Returns the running game, under the loading view or played; `None` while it opens.
  pub(crate) fn get_running(&self) -> Option<&GameRunning> {
    self.running.as_ref()
  }

  pub(crate) fn get_running_mut(&mut self) -> Option<&mut GameRunning> {
    self.running.as_mut()
  }

  /// Advances the load by a frame: takes opening news (keeping the picture, starting the game in `view` with current
  /// `settings`), follows renderer stages and keeps the loading view. Once every stage ended, the game is played.
  ///
  /// # Errors
  ///
  /// Returns an error when the game did not open or its loop did not start.
  pub(crate) fn advance(&mut self, view: &GameView, settings: &GameSettings) -> XrfResult<()> {
    let opened: Vec<GameOpened> = self.opening.as_ref().map(GameOpening::take).unwrap_or_default();

    for event in opened {
      match event {
        GameOpened::Picture(image) => self.loading_picture = Some(image),
        GameOpened::Session(session) => {
          let mut session: GameSession = (*session)?;

          // The loop wakes the main thread to each frame it publishes, rather than be looked at.
          session.loop_session.waker = Some(self.waker.clone());
          self.opening = None;
          self.running = Some(GameRunning::start(session, view, &self.camera_manager, settings)?);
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
