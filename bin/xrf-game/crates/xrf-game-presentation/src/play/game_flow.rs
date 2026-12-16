use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::TryRecvError;
use std::task::Waker;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_build_info::BuildInfo;
use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopAnswer, LoopOutcome};
use xrf_game_movement::MovementMode;
use xrf_game_overlay::{OverlayImage, OverlayLoading};
use xrf_game_server::{GameLevelEntered, GameLoadProgress, GameLoadStage};
use xrf_game_settings::GameSettings;
use xrf_game_state::{GameCommand, GameHost, GameLoadRequest, GameLoadSource, GamePauseReason, GameWorldCommand};

use crate::load::game_arrival::GameArrival;
use crate::load::game_loading::GameLoading;
use crate::load::game_opened::GameOpened;
use crate::load::game_opened_session::GameOpenedSession;
use crate::load::game_opening::GameOpening;
use crate::load::game_opening_request::GameOpeningRequest;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_run_host::GameRunHost;
use crate::load::game_travel::GameTravel;
use crate::load::game_travel_level::GameTravelLevel;
use crate::load::game_travel_request::GameTravelRequest;
use crate::load::game_travelled::GameTravelled;
use crate::play::game_flow_stage::GameFlowStage;
use crate::play::game_running::GameRunning;
use crate::render::game_view::GameView;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_control_rotation::GameControlRotation;

/// Main thread flow between window frames: no game, the menu showing, a game loading, drawing its view over the window
/// with the player held while the game opens on its own thread and its level streams, or the game played. A game
/// starts from a request and stops back to no game; starting stops the one before. The main thread never waits on a
/// load and draws its view every frame. The run's host, built by the first load, is kept for every later game.
pub struct GameFlow {
  loading: Option<GameLoading>,
  opening: Option<GameOpening>,
  running: Option<GameRunning>,
  /// Level change reading beside the running game, which its loop holds for (`GamePauseReason::LOAD`).
  travel: Option<GameTravel>,
  /// Level read for a level change, shown once the loop entered it.
  arrival: Option<GameArrival>,
  /// Whether a level change holds the running game's loop, released once its level streamed in or the change failed.
  is_held_for_travel: bool,
  /// Run's host: the mounted tree, configs, materials and audio, kept from the first load that built it.
  host: Option<GameRunHost>,
  /// Tree every game of the run is started on.
  tree: PathBuf,
  /// Movement mode a game started by name plays in.
  mode: MovementMode,
  /// Build the run names, which every game's saves name.
  build: BuildInfo,
  /// Whether a game that does not open ends play, as for a bridge's own start, rather than leaving no game.
  is_failure_fatal: bool,
  /// Pool the loads read on.
  pool: Arc<ThreadPool>,
  /// Camera manager: view target and actor control rotation, whichever game runs.
  camera_manager: Arc<GameCameraManager>,
  /// Loading view at the last flow advance; `None` once the load gave way.
  loading_view: Option<OverlayLoading>,
  /// Load picture from its arrival until the loading view layer takes it.
  loading_picture: Option<OverlayImage>,
  /// Why the last game did not open, until the overlay takes it to show.
  failure: Option<String>,
  /// Waker the load thread and game loop use to wake the main thread.
  waker: Waker,
}

impl GameFlow {
  /// Creates the flow with no game, starting games on `tree` in movement `mode` by `build` with reads on `pool`. Load
  /// threads, and later game loops, wake the main thread through `waker`.
  pub fn new(tree: PathBuf, mode: MovementMode, build: BuildInfo, pool: Arc<ThreadPool>, waker: Waker) -> Self {
    Self {
      loading: None,
      opening: None,
      running: None,
      travel: None,
      arrival: None,
      is_held_for_travel: false,
      host: None,
      tree,
      mode,
      build,
      is_failure_fatal: false,
      pool,
      camera_manager: Arc::new(GameCameraManager::default()),
      loading_view: None,
      loading_picture: None,
      failure: None,
      waker,
    }
  }

  /// Creates the request of unrecorded `game` from spawn `name` on the run's tree in its movement mode.
  pub(crate) fn create_request(&self, name: &str, game: GameLoadSource) -> GameLoadRequest {
    GameLoadRequest {
      tree: self.tree.clone(),
      spawn: name.to_owned(),
      game,
      mode: self.mode,
      recording: None,
      is_paused: false,
    }
  }

  /// Starts loading `request` with no game running or loading (`stop` first), waiting on the renderer's first frame
  /// too while `is_renderer_starting`. A game that does not open ends play when `is_failure_fatal`, else it leaves no
  /// game.
  ///
  /// # Errors
  ///
  /// Returns an error when the load thread cannot be started.
  pub fn start(
    &mut self,
    request: GameLoadRequest,
    is_renderer_starting: bool,
    is_failure_fatal: bool,
  ) -> XrfResult<()> {
    let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::list(self.host.is_none())));

    log::info!("Starting a new game from spawn '{}'", request.spawn);

    self.loading = Some(GameLoading::new(
      &request.spawn,
      Arc::clone(&progress),
      is_renderer_starting,
    ));
    self.opening = Some(GameOpening::start(
      GameOpeningRequest {
        load: request,
        host: self.host.clone(),
        build: self.build.clone(),
      },
      Arc::clone(&self.pool),
      Arc::clone(&progress),
      self.waker.clone(),
    )?);
    self.is_failure_fatal = is_failure_fatal;
    self.failure = None;

    Ok(())
  }

  /// Stops the game running or loading, `view` letting go of its level, back to no game; returns whether there was one.
  /// A load stopped finishes alone on its thread, its result discarded.
  pub fn stop(&mut self, view: &GameView) -> bool {
    let is_opening: bool = self.opening.take().is_some();
    let is_loading: bool = self.loading.take().is_some();

    self.travel = None;
    self.arrival = None;
    self.is_held_for_travel = false;
    self.loading_view = None;
    self.loading_picture = None;
    // A free camera flying over the stopped game lands, so the next game's view starts on its actor.
    self.camera_manager.follow_actor();

    match self.running.take() {
      Some(running) => running.stop(view),
      None if is_opening || is_loading => {
        view.hide();
        log::info!("Game load stopped");
      }
      None => return false,
    }

    true
  }

  /// Moves the game played to game graph level `level`, as `travel` asks: holds its loop, reads the level beside
  /// it, enters it at a stepped tick and shows it, releasing the loop once it streamed in.
  ///
  /// # Errors
  ///
  /// Returns an error with no game played, while a load or another level change runs, or when the reading thread
  /// cannot start.
  pub(crate) fn jump_to_level(&mut self, level: &str) -> XrfResult<()> {
    if self.get_stage() != GameFlowStage::Playing || self.travel.is_some() || self.arrival.is_some() {
      return Err(XrfError::invalid(
        "a level changes only in a game played, with no load running",
      ));
    }

    self.begin_travel(level.to_owned(), None)
  }

  /// Shows the loading view over the level played while save `name` is put in place, until the cut declared for it,
  /// a restore cut past `before`, settles: every save load shows it, one in place too.
  pub(crate) fn begin_restore(&mut self, name: &str, before: u64) {
    // A save put in place reads no stage of the simulation's: the view's streaming alone shows.
    let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&[]));

    self.loading = Some(GameLoading::restoring(name, progress, before));
  }

  /// Takes the loading view of a save not put in place down again.
  pub(crate) fn abandon_restore(&mut self) {
    self.loading = None;
    self.loading_view = None;
  }

  /// Lists the game graph's level names of the running game; empty with none.
  pub(crate) fn list_levels(&self) -> Vec<String> {
    self
      .running
      .as_ref()
      .map(|running| running.get_simulation().list_level_names())
      .unwrap_or_default()
  }

  /// Holds the running game's loop and starts reading level `name`, simulated part included unless the loop `entered`
  /// it already, under a loading view of its own.
  fn begin_travel(&mut self, name: String, entered: Option<u32>) -> XrfResult<()> {
    let Some(running) = &self.running else {
      return Err(XrfError::invalid("no game runs to change the level of"));
    };
    let progress: Arc<GameLoadProgress> =
      Arc::new(GameLoadProgress::new(&GameLoadStage::list_travel(entered.is_none())));

    log::info!("Moving the game to level '{name}'");

    let travel: GameTravel = GameTravel::start(
      GameTravelRequest {
        levels: running.get_simulation().get_levels().clone(),
        host: Arc::clone(running.get_host()),
        name: name.clone(),
        entered,
        seed: running.get_simulation().get_seed(),
      },
      Arc::clone(&self.pool),
      Arc::clone(&progress),
      self.waker.clone(),
    )?;

    // The game stands still while its next level reads, as X-Ray's does; a replay too, which entered it already.
    drop(running.get_simulation().get_loop().pause(GamePauseReason::LOAD));
    self.is_held_for_travel = true;
    self.travel = Some(travel);
    self.loading = Some(GameLoading::new(&name, progress, false));
    self.failure = None;

    Ok(())
  }

  /// Takes the level change's news: the loading picture, then the level read, sent to the loop to enter at a stepped
  /// tick, and the loop's answer, after which `view` shows the level. A level that does not read or that the loop
  /// refuses leaves the game on its level, released, with why kept to show.
  fn advance_travel(&mut self, view: &GameView) {
    let travelled: Vec<GameTravelled> = self.travel.as_ref().map(GameTravel::take).unwrap_or_default();

    for event in travelled {
      match event {
        GameTravelled::Picture(image) => self.loading_picture = Some(image),
        GameTravelled::Level(level) => {
          let entered: Option<u32> = self.travel.take().and_then(|travel| travel.get_entered());

          match *level {
            Ok(level) => self.send_arrival(level, entered),
            Err(error) => {
              // A level a replay entered is not read again each frame: the replay plays on unseen.
              if let (Some(entered), Some(running)) = (entered, &mut self.running) {
                running.get_simulation_mut().pass_level(entered);
              }

              self.fail_travel(format!("The level did not load: {error}"));
            }
          }
        }
      }
    }

    let Some(arrival) = &self.arrival else {
      return;
    };
    let entered: Result<(), String> = match &arrival.answer {
      None => Ok(()),
      Some(answer) => match answer.try_recv() {
        Ok(LoopAnswer {
          outcome: LoopOutcome::Taken,
          ..
        }) => Ok(()),
        Ok(LoopAnswer {
          outcome: LoopOutcome::Refused(refusal),
          ..
        }) => Err(refusal.to_string()),
        Err(TryRecvError::Empty) => return,
        Err(TryRecvError::Disconnected) => Err(String::from("the game loop stopped before entering it")),
      },
    };

    match (entered, self.arrival.take(), &mut self.running) {
      (Ok(()), Some(arrival), Some(running)) => running.show_level(view, arrival.level, arrival.entered),
      (Err(refusal), _, _) => self.fail_travel(format!("The level was not entered: {refusal}")),
      _ => {}
    }
  }

  /// Sends `level`'s simulated part to the loop, which takes it at the one tick stepped under the hold, or waits no
  /// answer for one a replay `entered` already.
  fn send_arrival(&mut self, mut level: GameTravelLevel, entered: Option<u32>) {
    let Some(running) = &self.running else {
      return;
    };
    let arrival: GameArrival = match (level.entry.take(), entered) {
      (Some(entry), _) => match running
        .get_simulation()
        .get_loop()
        .send_answered(GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(entry))))
      {
        Ok(answer) => {
          drop(running.get_simulation().get_loop().step(GamePauseReason::LOAD, 1));

          GameArrival {
            level,
            answer: Some(answer),
            entered: running.get_simulation().get_entered() + 1,
          }
        }
        Err(refusal) => return self.fail_travel(format!("The level was not entered: {refusal}")),
      },
      (None, entered) => GameArrival {
        level,
        answer: None,
        entered: entered.unwrap_or_default(),
      },
    };

    self.arrival = Some(arrival);
  }

  /// Ends a level change that failed for `failure`, logged and kept to show, the game released on its level.
  fn fail_travel(&mut self, failure: String) {
    log::error!("{failure}");
    self.failure = Some(failure);
    self.travel = None;
    self.arrival = None;
    self.loading = None;
    self.loading_view = None;
    self.release_travel();
  }

  /// Releases the running game's loop from the level change's hold, once.
  fn release_travel(&mut self) {
    if !std::mem::take(&mut self.is_held_for_travel) {
      return;
    }

    if let Some(running) = &self.running {
      drop(running.get_simulation().get_loop().resume(GamePauseReason::LOAD));
    }
  }

  /// Returns the loading view to draw this frame; `None` while no load covers the level.
  pub(crate) fn get_loading_view(&self) -> Option<&OverlayLoading> {
    self.loading_view.as_ref()
  }

  /// Takes the loading view picture once after it arrived.
  pub(crate) fn take_loading_picture(&mut self) -> Option<OverlayImage> {
    self.loading_picture.take()
  }

  /// Returns the actor control rotation.
  pub(crate) fn get_control_rotation(&self) -> &Arc<GameControlRotation> {
    self.camera_manager.get_control_rotation()
  }

  /// Returns the view target.
  pub fn get_camera_manager(&self) -> &Arc<GameCameraManager> {
    &self.camera_manager
  }

  /// Faces the control rotation where a replayed session faced the player, so the actor view shows the recording
  /// whatever the mouse does, and the player takes over facing that way at its end. A free camera flies independently.
  pub(crate) fn follow_replay(&self) {
    if let Some(heading) = self
      .running
      .as_ref()
      .and_then(|running| running.get_simulation().get_replayed_heading())
    {
      self.get_control_rotation().face(heading);
    }
  }

  /// Returns the flow stage: loading while a load's view shows or its game still opens, else playing or no game.
  pub fn get_stage(&self) -> GameFlowStage {
    if self.loading.is_some() || self.opening.is_some() {
      GameFlowStage::Loading
    } else if self.running.is_some() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    }
  }

  /// Returns whether the menu shows: always with no game, over a game played while the menu holds it, never while one
  /// loads.
  pub fn is_menu_open(&self) -> bool {
    match self.get_stage() {
      GameFlowStage::Menu => true,
      GameFlowStage::Loading => false,
      GameFlowStage::Playing => self
        .running
        .as_ref()
        .is_some_and(|running| running.get_simulation().get_pace().is_held_by(GamePauseReason::MENU)),
    }
  }

  /// Takes why the last game did not open, once.
  pub(crate) fn take_failure(&mut self) -> Option<String> {
    self.failure.take()
  }

  /// Returns the running game, under the loading view or played; `None` while it opens or none runs.
  pub fn get_running(&self) -> Option<&GameRunning> {
    self.running.as_ref()
  }

  pub(crate) fn get_running_mut(&mut self) -> Option<&mut GameRunning> {
    self.running.as_mut()
  }

  /// Returns presentation's part of the run's host once a load built it, kept over the menu and every later game.
  pub fn get_presentation_host(&self) -> Option<&Arc<GamePresentationHost>> {
    self.host.as_ref().map(|host| &host.presentation)
  }

  /// Returns the game's own part of the run's host once a load built it: the tree, configs and materials.
  pub(crate) fn get_game_host(&self) -> Option<&Arc<GameHost>> {
    self.host.as_ref().map(|host| &host.game)
  }

  /// Returns the game played when it is settled on its level: no load running and no level change on its way, so a
  /// save names the level it stands on and a load in place finds the level it expects.
  pub(crate) fn get_settled_mut(&mut self) -> Option<&mut GameRunning> {
    let is_settled: bool =
      self.get_stage() == GameFlowStage::Playing && self.travel.is_none() && self.arrival.is_none();

    self.running.as_mut().filter(|_| is_settled)
  }

  /// Advances the load by a frame: takes opening news (keeping the host and the picture, starting the game in `view`
  /// with current `settings`, heard as the background is when `is_background`), follows renderer stages and keeps the
  /// loading view. Once every stage ended, the game is played. A game that does not open leaves no game, logged and
  /// kept to show (`take_failure`), unless its start made the failure fatal.
  ///
  /// # Errors
  ///
  /// Returns an error when a game whose failure is fatal did not open, or a loop did not start.
  pub(crate) fn advance(&mut self, view: &GameView, settings: &GameSettings, is_background: bool) -> XrfResult<()> {
    let opened: Vec<GameOpened> = self.opening.as_ref().map(GameOpening::take).unwrap_or_default();

    for event in opened {
      match event {
        GameOpened::Host(host) => {
          view.override_shaders(host.presentation.get_shader_overrides().clone());
          self.host = Some(host);
        }
        GameOpened::Picture(image) => self.loading_picture = Some(image),
        GameOpened::Session(session) => {
          self.opening = None;

          let mut opened: GameOpenedSession = match *session {
            Ok(opened) => opened,
            Err(error) if self.is_failure_fatal => return Err(error),
            Err(error) => {
              let failure: String = format!("The game did not start: {error}");

              log::error!("{failure}");
              self.failure = Some(failure);
              self.stop(view);

              return Ok(());
            }
          };

          // The loop wakes the main thread to each frame it publishes, rather than be looked at.
          opened.session.loop_session.waker = Some(self.waker.clone());
          self.running = Some(GameRunning::start(
            opened,
            view,
            &self.camera_manager,
            settings,
            is_background,
          )?);
        }
      }
    }

    self.advance_travel(view);

    // A replay entered a level the view does not show: it reads for the world while the replay holds.
    if self.travel.is_none()
      && self.arrival.is_none()
      && self.loading.is_none()
      && let Some(GameLevelEntered { name, entered }) = self
        .running
        .as_ref()
        .and_then(|running| running.get_simulation().find_level_entered())
      && let Err(error) = self.begin_travel(name, Some(entered))
    {
      if let Some(running) = &mut self.running {
        running.get_simulation_mut().pass_level(entered);
      }

      self.fail_travel(format!("The level the replay entered did not load: {error}"));
    }

    // While a level change reads, the view still shows the level left, so it is not followed yet.
    self.loading_view = if self.travel.is_some() || self.arrival.is_some() {
      self.loading.as_ref().map(|loading| loading.describe(None))
    } else {
      let restored: u64 = self.camera_manager.get_restored_cut();

      self.loading.as_mut().and_then(|loading| loading.update(view, restored))
    };

    // Done, or its wait ran out: the view gives way, to the game, or to none until a slow game opens.
    if self.loading_view.is_none() {
      self.loading = None;
      self.release_travel();
    }

    // The drawn frames read the cover with their camera; here it lifts once its cut settled and goes once faded.
    self.camera_manager.advance_cover(view.get_settle(), Instant::now());

    Ok(())
  }
}
