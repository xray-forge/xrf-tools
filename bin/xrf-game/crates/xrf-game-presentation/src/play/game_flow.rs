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

/// Presentation's state of the server's flow on the main thread: no game, the menu, a load or a game played.
///
/// It takes the server's notices, shows the levels the server enters and releases a load once its view ends. The main
/// thread never waits for a load. A seamless level change has no loading view: the game plays on, and the level is
/// swapped under a cover of the jump.
#[derive(Default)]
pub struct GameFlow {
  /// Load with a loading view, or `None`.
  loading: Option<GameLoading>,
  /// Seamless level change in progress, until its level shows.
  crossing: Option<GameLoadId>,
  /// Seamless level change whose level shows, released at the next advance.
  crossed: Option<GameLoadId>,
  /// Load started at launch, whose view also times the renderer's start, until that view begins.
  launch: Option<GameLoadId>,
  running: Option<GameRunning>,
  /// View target and the actor's control rotation, kept across games.
  camera_manager: Arc<GameCameraManager>,
  /// Visible parts of the HUD, kept across games.
  hud_visibility: Arc<GameHudVisibility>,
  /// Loading view of the last advance.
  loading_view: Option<OverlayLoading>,
  /// Loading picture, until the overlay takes it.
  loading_picture: Option<OverlayImage>,
  /// Reason the run's host or the last game did not open or the last level change failed, until the overlay takes it.
  failure: Option<String>,
  /// Verdict of a replay that must end the run, until play takes it.
  replayed: Option<GameReplayVerdict>,
}

impl GameFlow {
  /// Times the renderer's start in the view of `load`, the game started at launch.
  pub(crate) fn time_renderer(&mut self, load: GameLoadId) {
    self.launch = Some(load);
  }

  /// Applies the server's `notices` in order.
  ///
  /// `settings` and `is_background` apply to a game that opens. `restored` must be the camera manager's latest restore
  /// cut from before the server's pump that made the notices, so that a restore waits for its own cut.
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
        GameServerNotice::HostFailed(failure) => self.failure = Some(failure),
        GameServerNotice::Loading {
          load,
          kind,
          name,
          progress,
          started,
        } => self.begin_loading(kind, GameLoading::new(load, name, progress, started), restored),
        GameServerNotice::Picture(image) => self.loading_picture = Some(image),
        // From its next frames, the loop places the player on the new level, which the old one would still draw.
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
          if let (Some(running), Some(simulation)) = (&mut self.running, server.get_simulation()) {
            running.preload(view, simulation.get_level(), *preloaded);
          }
        }
        GameServerNotice::Restored(heading) => {
          if let Some(running) = &self.running {
            running.take_restored(heading);
          }
        }
        GameServerNotice::Failed { load, kind, failure } => self.fail_loading(load, kind, failure),
        GameServerNotice::Stopped => {
          // The world's providers hold the stopped loop's frames, so they are released here for every kind of stop.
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

  /// Starts showing `loading`, a load of `kind`. A seamless level change is only followed.
  ///
  /// `restored` is the latest restore cut from before the load.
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

  /// Ends the view of the server's `load` of `kind`, which failed for `failure`.
  ///
  /// The reason is kept for the overlay, except for a restore, whose requester is answered instead. A failed seamless
  /// level change also withdraws its cover.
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

  /// Removes the loading view and its picture.
  fn end_loading(&mut self) {
    self.loading = None;
    self.loading_view = None;
    self.loading_picture = None;
  }

  /// Drops everything of the game the server stopped, once the view has hidden its level.
  fn let_go(&mut self) {
    self.end_loading();
    self.crossing = None;
    self.crossed = None;
    self.running = None;
    // The next game's view starts on its actor, and uncovered though the game stopped during a covered level change.
    self.camera_manager.follow_actor();
    self.camera_manager.withdraw_cover();
  }

  /// Returns the loading view of this frame, or `None` while no load covers the level.
  pub(crate) fn get_loading_view(&self) -> Option<&OverlayLoading> {
    self.loading_view.as_ref()
  }

  /// Takes the picture of the loading view, once.
  pub(crate) fn take_loading_picture(&mut self) -> Option<OverlayImage> {
    self.loading_picture.take()
  }

  /// Returns the actor's control rotation.
  pub(crate) fn get_control_rotation(&self) -> &Arc<GameControlRotation> {
    self.camera_manager.get_control_rotation()
  }

  /// Returns the camera manager.
  pub fn get_camera_manager(&self) -> &Arc<GameCameraManager> {
    &self.camera_manager
  }

  /// Returns the visible parts of the HUD.
  pub fn get_hud_visibility(&self) -> &Arc<GameHudVisibility> {
    &self.hud_visibility
  }

  /// Turns the control rotation to the replayed player's heading, so the view shows the recording and play continues
  /// from it.
  ///
  /// A free camera is not affected.
  pub(crate) fn follow_replay(&self, simulation: &GameSimulation) {
    if let Some(heading) = simulation.get_replayed_heading() {
      self.get_control_rotation().face(heading);
    }
  }

  /// Takes the reason the run's host or the last game did not open or the last level change failed, once.
  pub(crate) fn take_failure(&mut self) -> Option<String> {
    self.failure.take()
  }

  /// Takes the verdict of a replay that must end the run, once it reached its end.
  pub(crate) fn take_replayed(&mut self) -> Option<GameReplayVerdict> {
    self.replayed.take()
  }

  /// Returns the running game, also under the loading view, or `None` until it opens.
  pub fn get_running(&self) -> Option<&GameRunning> {
    self.running.as_ref()
  }

  pub(crate) fn get_running_mut(&mut self) -> Option<&mut GameRunning> {
    self.running.as_mut()
  }

  /// Advances the loads and level streaming by a frame, after the server's notices were taken.
  ///
  /// A load is released on the server once its view ends or times out.
  pub(crate) fn advance(&mut self, server: &mut GameServer<GamePresentationLoad>, view: &GameView) {
    let restored: u64 = self.camera_manager.get_restored_cut();

    self.loading_view = self.loading.as_mut().and_then(|loading| loading.update(view, restored));

    // The load is done or timed out.
    if self.loading_view.is_none()
      && let Some(loading) = self.loading.take()
    {
      server.release(loading.get_load());
    }

    // A seamless level change is done once its level shows.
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

    // The cover lifts once its cut has settled and ends once faded.
    self.camera_manager.advance_cover(view.get_settle(), Instant::now());
    view.set_covered(self.loading_view.is_some());
  }
}
