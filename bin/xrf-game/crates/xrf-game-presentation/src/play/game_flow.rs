use std::sync::Arc;
use std::time::Instant;

use xrf_game_overlay::{OverlayImage, OverlayLoading};
use xrf_game_server::{GameLoadId, GameLoadKind, GameReplayVerdict, GameServer, GameServerNotice, GameSimulation};
use xrf_game_settings::GameSettings;

use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::load::game_loading::GameLoading;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::play::game_running::GameRunning;
use crate::render::game_view::GameView;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_control_rotation::GameControlRotation;

/// Main thread flow between window frames, as presentation shows the server's: no game, the menu showing, a game
/// loading, drawing its view over the window with the player held while the game opens, changes levels or takes a save
/// on the server and its level streams, or the game played. It follows the server's notices, showing a level the server
/// entered and releasing a load's hold once its view ended. A seamless level change shows no loading view: the game
/// plays on while it reads, and its level is swapped in under the jump cover. The main thread never waits on a load and
/// draws its view every frame.
#[derive(Default)]
pub struct GameFlow {
  /// The server's load shown, its hold released once its view ends; `None` while none is, or once it gave way.
  loading: Option<GameLoading>,
  /// The seamless level change the server runs, shown by no loading view, until its level is shown.
  crossing: Option<GameLoadId>,
  /// The seamless level change whose level was shown since the last advance, its hold released at the next.
  crossed: Option<GameLoadId>,
  /// The load started at launch, whose view times the renderer's start; `None` once its view began, or with none.
  launch: Option<GameLoadId>,
  running: Option<GameRunning>,
  /// Camera manager: view target and actor control rotation, whichever game runs.
  camera_manager: Arc<GameCameraManager>,
  /// What of the HUD shows, whichever game runs.
  hud_visibility: Arc<GameHudVisibility>,
  /// Loading view at the last flow advance; `None` once the load gave way.
  loading_view: Option<OverlayLoading>,
  /// Load picture from its arrival until the loading view layer takes it.
  loading_picture: Option<OverlayImage>,
  /// Why the last game did not open or the last level change failed, until the overlay takes it to show.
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
  /// `is_background`, a level entered is shown in place of the level left, a save put in place is taken over, a load
  /// that failed is shown no more, a game stopped is let go and a replay's verdict at its end is kept for play.
  /// `restored` is the camera manager's latest restore cut before the pump the notices came from, which alone puts a
  /// save in place, so the load of one waits for its own cut.
  pub(crate) fn take_notices(
    &mut self,
    notices: Vec<GameServerNotice<GamePresentationLoad>>,
    server: &GameServer<GamePresentationLoad>,
    view: &GameView,
    settings: &GameSettings,
    is_background: bool,
    restored: u64,
  ) {
    for notice in notices {
      match notice {
        GameServerNotice::Host(host) => view.override_shaders(host.get_shader_overrides().clone()),
        GameServerNotice::Loading {
          load,
          kind,
          name,
          progress,
          started,
        } => self.begin_loading(kind, GameLoading::new(load, name, progress, started), restored),
        GameServerNotice::Picture(image) => self.loading_picture = Some(image),
        // The loop stands the player on the level from its next frames, which the level left behind would draw.
        GameServerNotice::Entering => self.camera_manager.cover_level(Instant::now()),
        GameServerNotice::Opened(opened) => {
          if let Some(simulation) = server.get_simulation() {
            self.running = Some(GameRunning::start(
              *opened,
              simulation,
              view,
              &self.camera_manager,
              &self.hud_visibility,
              settings,
              is_background,
            ));
          }
        }
        GameServerNotice::Entered(entered) => {
          if let Some(loading) = &mut self.loading {
            loading.enter_level();
          }

          if let (Some(running), Some(simulation)) = (&mut self.running, server.get_simulation()) {
            running.show_level(view, simulation, *entered);
          }

          if let Some(load) = self.crossing.take() {
            self.camera_manager.show_covered_level(Instant::now());
            self.crossed = Some(load);
          }
        }
        GameServerNotice::Preloaded(preloaded) => {
          log::info!("Keeping level '{}' loaded", preloaded.name);

          if let (Some(running), Some(simulation)) = (&mut self.running, server.get_simulation()) {
            running.preload(view, simulation.get_level(), &preloaded.name, Arc::new(preloaded.level));
          }
        }
        GameServerNotice::Restored(heading) => {
          if let Some(running) = &self.running {
            running.take_restored(heading);
          }
        }
        GameServerNotice::Failed { load, kind, failure } => self.fail_loading(load, kind, failure),
        GameServerNotice::Stopped => {
          // The world's providers hold the stopped loop's frames, never the loop, so it lets them go here whatever
          // stopped the game.
          view.hide();

          if let Some(running) = &mut self.running {
            running.unload_levels(view);
          }

          self.let_go();
        }
        GameServerNotice::Replayed(verdict) => self.replayed = Some(verdict),
      }
    }
  }

  /// Shows `loading`, a load of `kind` the server began, `restored` being the latest restore cut before it; a seamless
  /// level change is followed with no loading view.
  pub(crate) fn begin_loading(&mut self, kind: GameLoadKind, loading: GameLoading, restored: u64) {
    let is_launch: bool = self.launch.take_if(|launch| *launch == loading.get_load()).is_some();

    self.failure = None;
    self.loading = Some(match kind {
      GameLoadKind::Opening if is_launch => loading.with_renderer(),
      GameLoadKind::Opening => loading,
      GameLoadKind::Travel => loading.awaiting_level(),
      GameLoadKind::Restore => loading.with_restore_after(restored),
      GameLoadKind::SeamlessTravel => {
        self.crossing = Some(loading.get_load());

        return;
      }
    });
  }

  /// Takes the view of the server's `load` of `kind` down, which failed for `failure`, kept to show unless the load's
  /// asker is answered it; the view of any other load stays. A seamless level change that failed takes its cover down.
  pub(crate) fn fail_loading(&mut self, load: GameLoadId, kind: GameLoadKind, failure: String) {
    match kind {
      GameLoadKind::Opening | GameLoadKind::Travel | GameLoadKind::SeamlessTravel => self.failure = Some(failure),
      GameLoadKind::Restore => {}
    }

    if self.crossing.take_if(|crossing| *crossing == load).is_some() {
      self.camera_manager.withdraw_cover();
    }

    if self.is_shown(load) {
      self.end_loading();
    }
  }

  /// Returns whether the loading view shows the server's `load`.
  pub(crate) fn is_shown(&self, load: GameLoadId) -> bool {
    self.loading.as_ref().is_some_and(|loading| loading.get_load() == load)
  }

  /// Takes the loading view down with its picture.
  fn end_loading(&mut self) {
    self.loading = None;
    self.loading_view = None;
    self.loading_picture = None;
  }

  /// Lets go of the game the server stopped, the view having let go of its level: its loading view and what showed it,
  /// back to no game.
  fn let_go(&mut self) {
    self.end_loading();
    self.crossing = None;
    self.crossed = None;
    self.running = None;
    // A free camera flying over the stopped game lands, so the next game's view starts on its actor.
    self.camera_manager.follow_actor();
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

  /// Returns what of the HUD shows.
  pub fn get_hud_visibility(&self) -> &Arc<GameHudVisibility> {
    &self.hud_visibility
  }

  /// Faces the control rotation where `simulation`'s replay faced the player, so the actor view shows the recording
  /// whatever the mouse does, and the player takes over facing that way at its end. A free camera flies independently.
  pub(crate) fn follow_replay(&self, simulation: &GameSimulation) {
    if let Some(heading) = simulation.get_replayed_heading() {
      self.get_control_rotation().face(heading);
    }
  }

  /// Takes why the last game did not open or the last level change failed, once.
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

  /// Advances the flow by a frame, the server's notices taken: follows the renderer's stages in `view`, keeps the
  /// loading view and tells `view` whether it covers the level. Once a load's view ended or gave way, its hold on the
  /// server is released.
  pub(crate) fn advance(&mut self, server: &mut GameServer<GamePresentationLoad>, view: &GameView) {
    let restored: u64 = self.camera_manager.get_restored_cut();

    self.loading_view = self.loading.as_mut().and_then(|loading| loading.update(view, restored));

    // Done, or its wait ran out: the view gives way, to the game, or to none until a slow game opens.
    if self.loading_view.is_none()
      && let Some(loading) = self.loading.take()
    {
      server.release(loading.get_load());
    }

    // Its level shown, a seamless level change is done; the game played on throughout.
    if let Some(load) = self.crossed.take() {
      server.release(load);
    }

    let wanted: Vec<String> = match (&mut self.running, server.get_simulation()) {
      (Some(running), Some(simulation)) => running.follow_streaming(view, simulation),
      _ => Vec::new(),
    };

    for level in wanted {
      if let Err(error) = server.preload(&level) {
        log::error!("The level '{level}' was not preloaded: {error}");
      }
    }

    // The drawn frames read the cover with their camera; here it lifts once its cut settled and goes once faded.
    self.camera_manager.advance_cover(view.get_settle(), Instant::now());
    view.set_covered(self.loading_view.is_some());
  }
}
