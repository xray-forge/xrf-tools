use std::sync::Arc;
use std::sync::mpsc::TryRecvError;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopAnswer, LoopOutcome};
use xrf_game_overlay::{OverlayImage, OverlayLoading};
use xrf_game_server::{
  GameFlowStage, GameLevelEntered, GameLoadId, GameLoadProgress, GameLoadStage, GameServer, GameServerNotice,
  GameSimulation,
};
use xrf_game_settings::GameSettings;
use xrf_game_state::{GameCommand, GamePauseReason, GameReplayVerdict, GameWorldCommand};

use crate::load::game_arrival::GameArrival;
use crate::load::game_loading::GameLoading;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::load::game_travel::GameTravel;
use crate::load::game_travel_level::GameTravelLevel;
use crate::load::game_travel_request::GameTravelRequest;
use crate::load::game_travelled::GameTravelled;
use crate::play::game_running::GameRunning;
use crate::render::game_view::GameView;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_control_rotation::GameControlRotation;

/// Main thread flow between window frames, as presentation shows the server's: no game, the menu showing, a game
/// loading, drawing its view over the window with the player held while the game opens on the server and its level
/// streams, or the game played. It follows the server's notices, releasing a load's hold once its view ended, and
/// moves the game played between levels. The main thread never waits on a load and draws its view every frame.
#[derive(Default)]
pub struct GameFlow {
  loading: Option<GameLoading>,
  /// The server's load the loading view holds, released once the view ends; `None` for a level change's or a save's.
  held: Option<GameLoadId>,
  /// The load started at launch, whose view times the renderer's start; `None` once its view began, or with none.
  launch: Option<GameLoadId>,
  running: Option<GameRunning>,
  /// Level change reading beside the running game, which its loop holds for (`GamePauseReason::LOAD`).
  travel: Option<GameTravel>,
  /// Level read for a level change, shown once the loop entered it.
  arrival: Option<GameArrival>,
  /// Whether a level change holds the running game's loop, released once its level streamed in or the change failed.
  is_held_for_travel: bool,
  /// Camera manager: view target and actor control rotation, whichever game runs.
  camera_manager: Arc<GameCameraManager>,
  /// Loading view at the last flow advance; `None` once the load gave way.
  loading_view: Option<OverlayLoading>,
  /// Load picture from its arrival until the loading view layer takes it.
  loading_picture: Option<OverlayImage>,
  /// Why the last game did not open, until the overlay takes it to show.
  failure: Option<String>,
  /// Verdict of a replay asked to end the run at its recording's end, once it reached it, until play takes it.
  replayed: Option<GameReplayVerdict>,
}

impl GameFlow {
  /// Times the renderer's start in the view of `load`, the game started at launch, begun before the renderer drew.
  pub(crate) fn time_renderer(&mut self, load: GameLoadId) {
    self.launch = Some(load);
  }

  /// Takes the server's `notices` in order: the host's shader overrides go to `view`, a load is shown by its view and
  /// picture, a game opened is shown in `view` with current `settings`, heard as the background is when
  /// `is_background`, why a game did not open is kept to show, a game stopped is let go and a replay's verdict at its
  /// end is kept for play.
  pub(crate) fn take_notices(
    &mut self,
    notices: Vec<GameServerNotice<GamePresentationLoad>>,
    server: &GameServer<GamePresentationLoad>,
    view: &GameView,
    settings: &GameSettings,
    is_background: bool,
  ) {
    for notice in notices {
      match notice {
        GameServerNotice::Host(host) => view.override_shaders(host.get_shader_overrides().clone()),
        GameServerNotice::Loading {
          load,
          name,
          progress,
          started,
        } => {
          let is_launch: bool = self.launch.take_if(|launch| *launch == load).is_some();

          self.loading = Some(GameLoading::new(&name, progress, started, is_launch));
          self.held = Some(load);
          self.failure = None;
        }
        GameServerNotice::Picture(image) => self.loading_picture = Some(image),
        GameServerNotice::Opened(opened) => {
          if let Some(simulation) = server.get_simulation() {
            self.running = Some(GameRunning::start(
              *opened,
              simulation,
              view,
              &self.camera_manager,
              settings,
              is_background,
            ));
          }
        }
        GameServerNotice::Failed(failure) => {
          self.failure = Some(failure);
          view.hide();
          self.let_go();
        }
        GameServerNotice::Stopped => self.let_go(),
        GameServerNotice::Replayed(verdict) => self.replayed = Some(verdict),
      }
    }
  }

  /// Lets go of the game the server stopped, or whose load failed, the view having let go of its level: its loading
  /// view, level change and what showed it, back to no game.
  fn let_go(&mut self) {
    self.loading = None;
    self.held = None;
    self.running = None;
    self.travel = None;
    self.arrival = None;
    self.is_held_for_travel = false;
    self.loading_view = None;
    self.loading_picture = None;
    // A free camera flying over the stopped game lands, so the next game's view starts on its actor.
    self.camera_manager.follow_actor();
  }

  /// Moves the game the server plays to game graph level `level`, as `travel` asks: holds its loop, reads the level
  /// beside it, enters it at a stepped tick and shows it, releasing the loop once it streamed in.
  ///
  /// # Errors
  ///
  /// Returns an error with no game played, while a load or another level change runs, or when the reading thread
  /// cannot start.
  pub(crate) fn jump_to_level(&mut self, server: &GameServer<GamePresentationLoad>, level: &str) -> XrfResult<()> {
    if self.get_stage(server) != GameFlowStage::Playing || self.travel.is_some() || self.arrival.is_some() {
      return Err(XrfError::invalid(
        "a level changes only in a game played, with no load running",
      ));
    }

    self.begin_travel(server, level.to_owned(), None)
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

  /// Holds the loop of the game the server runs and starts reading level `name`, simulated part included unless the
  /// loop `entered` it already, under a loading view of its own.
  fn begin_travel(
    &mut self,
    server: &GameServer<GamePresentationLoad>,
    name: String,
    entered: Option<u32>,
  ) -> XrfResult<()> {
    let (Some(running), Some(simulation)) = (&self.running, server.get_simulation()) else {
      return Err(XrfError::invalid("no game runs to change the level of"));
    };
    let progress: Arc<GameLoadProgress> =
      Arc::new(GameLoadProgress::new(&GameLoadStage::list_travel(entered.is_none())));

    log::info!("Moving the game to level '{name}'");

    let travel: GameTravel = GameTravel::start(
      GameTravelRequest {
        levels: simulation.get_levels().clone(),
        host: Arc::clone(running.get_host()),
        name: name.clone(),
        entered,
        seed: simulation.get_seed(),
      },
      Arc::clone(server.get_pool()),
      Arc::clone(&progress),
      server.create_waker(),
    )?;

    // The game stands still while its next level reads, as X-Ray's does; a replay too, which entered it already.
    drop(simulation.get_loop().pause(GamePauseReason::LOAD));
    self.is_held_for_travel = true;
    self.travel = Some(travel);
    self.loading = Some(GameLoading::new(&name, progress, Instant::now(), false));
    self.failure = None;

    Ok(())
  }

  /// Takes the level change's news: the loading picture, then the level read, sent to the server's loop to enter at a
  /// stepped tick, and the loop's answer, after which `view` shows the level. A level that does not read or that the
  /// loop refuses leaves the game on its level, released, with why kept to show.
  fn advance_travel(&mut self, server: &mut GameServer<GamePresentationLoad>, view: &GameView) {
    let travelled: Vec<GameTravelled> = self.travel.as_ref().map(GameTravel::take).unwrap_or_default();

    for event in travelled {
      match event {
        GameTravelled::Picture(image) => self.loading_picture = Some(image),
        GameTravelled::Level(level) => {
          let entered: Option<u32> = self.travel.take().and_then(|travel| travel.get_entered());

          match *level {
            Ok(level) => self.send_arrival(server, level, entered),
            Err(error) => {
              // A level a replay entered is not read again each frame: the replay plays on unseen.
              if let (Some(entered), Some(simulation)) = (entered, server.get_simulation_mut()) {
                simulation.pass_level(entered);
              }

              self.fail_travel(server, format!("The level did not load: {error}"));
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

    match (
      entered,
      self.arrival.take(),
      &mut self.running,
      server.get_simulation_mut(),
    ) {
      (Ok(()), Some(arrival), Some(running), Some(simulation)) => {
        running.show_level(view, simulation, arrival.level, arrival.entered);
      }
      (Err(refusal), _, _, _) => self.fail_travel(server, format!("The level was not entered: {refusal}")),
      _ => {}
    }
  }

  /// Sends `level`'s simulated part to the server's loop, which takes it at the one tick stepped under the hold, or
  /// waits no answer for one a replay `entered` already.
  fn send_arrival(
    &mut self,
    server: &GameServer<GamePresentationLoad>,
    mut level: GameTravelLevel,
    entered: Option<u32>,
  ) {
    let Some(simulation) = server.get_simulation() else {
      return;
    };
    let arrival: GameArrival = match (level.entry.take(), entered) {
      (Some(entry), _) => match simulation
        .get_loop()
        .send_answered(GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(entry))))
      {
        Ok(answer) => {
          drop(simulation.get_loop().step(GamePauseReason::LOAD, 1));

          GameArrival {
            level,
            answer: Some(answer),
            entered: simulation.get_entered() + 1,
          }
        }
        Err(refusal) => return self.fail_travel(server, format!("The level was not entered: {refusal}")),
      },
      (None, entered) => GameArrival {
        level,
        answer: None,
        entered: entered.unwrap_or_default(),
      },
    };

    self.arrival = Some(arrival);
  }

  /// Ends a level change that failed for `failure`, logged and kept to show, the server's game released on its level.
  fn fail_travel(&mut self, server: &GameServer<GamePresentationLoad>, failure: String) {
    log::error!("{failure}");
    self.failure = Some(failure);
    self.travel = None;
    self.arrival = None;
    self.loading = None;
    self.loading_view = None;
    self.release_travel(server);
  }

  /// Releases the server's loop from the level change's hold, once.
  fn release_travel(&mut self, server: &GameServer<GamePresentationLoad>) {
    if !std::mem::take(&mut self.is_held_for_travel) {
      return;
    }

    if let Some(simulation) = server.get_simulation() {
      drop(simulation.get_loop().resume(GamePauseReason::LOAD));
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

  /// Faces the control rotation where `simulation`'s replay faced the player, so the actor view shows the recording
  /// whatever the mouse does, and the player takes over facing that way at its end. A free camera flies independently.
  pub(crate) fn follow_replay(&self, simulation: &GameSimulation) {
    if let Some(heading) = simulation.get_replayed_heading() {
      self.get_control_rotation().face(heading);
    }
  }

  /// Returns the flow stage: loading while a load's view shows or the server holds a load, else the server's stage.
  pub(crate) fn get_stage(&self, server: &GameServer<GamePresentationLoad>) -> GameFlowStage {
    if self.loading.is_some() {
      GameFlowStage::Loading
    } else {
      server.get_stage()
    }
  }

  /// Returns whether the server's game is settled on its level: played, with no load running and no level change on
  /// its way, so a save names the level it stands on and a load in place finds the level it expects.
  pub(crate) fn is_settled(&self, server: &GameServer<GamePresentationLoad>) -> bool {
    self.get_stage(server) == GameFlowStage::Playing && self.travel.is_none() && self.arrival.is_none()
  }

  /// Takes why the last game did not open, once.
  pub(crate) fn take_failure(&mut self) -> Option<String> {
    self.failure.take()
  }

  /// Takes the verdict of a replay asked to end the run at its recording's end, once it reached it.
  pub(crate) fn take_replayed(&mut self) -> Option<GameReplayVerdict> {
    self.replayed.take()
  }

  /// Returns the running game as presentation shows it, under the loading view or played; `None` while it opens or
  /// none runs.
  pub fn get_running(&self) -> Option<&GameRunning> {
    self.running.as_ref()
  }

  pub(crate) fn get_running_mut(&mut self) -> Option<&mut GameRunning> {
    self.running.as_mut()
  }

  /// Advances the flow by a frame, the server's notices taken: follows a level change, follows the renderer's stages
  /// in `view` and keeps the loading view. Once a load's view ended or gave way, its hold on the server is released.
  pub(crate) fn advance(&mut self, server: &mut GameServer<GamePresentationLoad>, view: &GameView) {
    self.advance_travel(server, view);

    // A replay entered a level the view does not show: it reads for the world while the replay holds.
    if self.travel.is_none()
      && self.arrival.is_none()
      && self.loading.is_none()
      && let Some(GameLevelEntered { name, entered }) =
        server.get_simulation().and_then(GameSimulation::find_level_entered)
      && let Err(error) = self.begin_travel(server, name, Some(entered))
    {
      if let Some(simulation) = server.get_simulation_mut() {
        simulation.pass_level(entered);
      }

      self.fail_travel(server, format!("The level the replay entered did not load: {error}"));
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
      self.release_travel(server);

      if let Some(load) = self.held.take() {
        server.release(load);
      }
    }

    // The drawn frames read the cover with their camera; here it lifts once its cut settled and goes once faded.
    self.camera_manager.advance_cover(view.get_settle(), Instant::now());
  }
}
