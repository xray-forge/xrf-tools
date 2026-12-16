use std::sync::Arc;
use std::time::Instant;

use xrf_game_overlay::{OverlayImage, OverlayLoading};
use xrf_game_server::{GameFlowStage, GameLoadId, GameLoadProgress, GameServer, GameServerNotice, GameSimulation};
use xrf_game_settings::GameSettings;
use xrf_game_state::GameReplayVerdict;

use crate::load::game_loading::GameLoading;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::play::game_running::GameRunning;
use crate::render::game_view::GameView;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_control_rotation::GameControlRotation;

/// Main thread flow between window frames, as presentation shows the server's: no game, the menu showing, a game
/// loading, drawing its view over the window with the player held while the game opens or changes levels on the server
/// and its level streams, or the game played. It follows the server's notices, showing a level the server entered and
/// releasing a load's hold once its view ended. The main thread never waits on a load and draws its view every frame.
#[derive(Default)]
pub struct GameFlow {
  loading: Option<GameLoading>,
  /// The server's load the loading view holds, released once the view ends; `None` for a save's.
  held: Option<GameLoadId>,
  /// The load started at launch, whose view times the renderer's start; `None` once its view began, or with none.
  launch: Option<GameLoadId>,
  running: Option<GameRunning>,
  /// Whether a level change of the running game reads, the view showing the level left until the server entered the
  /// next, so the loading view does not follow the view yet.
  is_travelling: bool,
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
  /// `is_background`, a level entered is shown in place of the level left, why a load failed is kept to show, a game
  /// stopped is let go and a replay's verdict at its end is kept for play.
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

          // A load begun over a game shown is a level change: the server stopped any game before opening one.
          self.is_travelling = self.running.is_some();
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
        GameServerNotice::Entered(entered) => {
          self.is_travelling = false;

          if let (Some(running), Some(simulation)) = (&mut self.running, server.get_simulation()) {
            running.show_level(view, simulation, *entered);
          }
        }
        GameServerNotice::Failed(failure) => {
          self.failure = Some(failure);

          // A level change that failed leaves the game on the level shown; a game that did not open leaves none.
          if std::mem::take(&mut self.is_travelling) {
            self.loading = None;
            self.held = None;
            self.loading_view = None;
          } else {
            view.hide();
            self.let_go();
          }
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
    self.is_travelling = false;
    self.loading_view = None;
    self.loading_picture = None;
    // A free camera flying over the stopped game lands, so the next game's view starts on its actor.
    self.camera_manager.follow_actor();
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

  /// Returns whether the server's game is settled on its level: played, with no load running, a level change's
  /// included, so a save names the level it stands on and a load in place finds the level it expects.
  pub(crate) fn is_settled(&self, server: &GameServer<GamePresentationLoad>) -> bool {
    self.get_stage(server) == GameFlowStage::Playing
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

  /// Advances the flow by a frame, the server's notices taken: follows the renderer's stages in `view` and keeps the
  /// loading view. Once a load's view ended or gave way, its hold on the server is released.
  pub(crate) fn advance(&mut self, server: &mut GameServer<GamePresentationLoad>, view: &GameView) {
    // While a level change reads, the view still shows the level left, so it is not followed yet.
    self.loading_view = if self.is_travelling {
      self.loading.as_ref().map(|loading| loading.describe(None))
    } else {
      let restored: u64 = self.camera_manager.get_restored_cut();

      self.loading.as_mut().and_then(|loading| loading.update(view, restored))
    };

    // Done, or its wait ran out: the view gives way, to the game, or to none until a slow game opens.
    if self.loading_view.is_none() {
      self.loading = None;

      if let Some(load) = self.held.take() {
        server.release(load);
      }
    }

    // The drawn frames read the cover with their camera; here it lifts once its cut settled and goes once faded.
    self.camera_manager.advance_cover(view.get_settle(), Instant::now());
  }
}
