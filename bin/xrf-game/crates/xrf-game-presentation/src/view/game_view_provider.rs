use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_game_contract::PlayerLens;
use xrf_game_loop::{LoopRead, LoopSnapshots};
use xrf_game_objects::TeleportKind;
use xrf_game_state::GameFrame;
use xrf_renderer_contract::CameraJump;
use xrf_world::{WorldHostCamera, WorldHostClock, WorldHostPause, WorldHostView, WorldViewProvider};

use crate::hud::game_hud_part::GameHudPart;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_drawn_camera::GameDrawnCamera;
use crate::view::game_view_marks::GameViewMarks;
use crate::visual::game_player_hud::GamePlayerHud;

/// Provides the game's camera and time of day to the world at the start of each rendered frame.
///
/// The camera comes from `GameCameraManager`: the actor's view is interpolated one tick behind, and a free camera is at
/// its pose of that moment. While the loop stands still, the actor's view and the day hold at the latest tick, and the
/// world pauses its weather, wind, effects and sound.
///
/// Each shown level has its own provider, which declares each frame's jump since its previous frame, the first being a
/// cut.
pub(crate) struct GameViewProvider {
  snapshots: Arc<LoopSnapshots<GameFrame>>,
  camera_manager: Arc<GameCameraManager>,
  /// Lens of the camera; its pose is replaced each frame.
  lens: WorldHostCamera,
  /// First-person hands and weapon, whose lens applies while the view is on the actor; `None` draws none.
  player_hud: Option<Arc<GamePlayerHud>>,
  /// Visible parts of the HUD, including the hands and weapon.
  hud_visibility: Arc<GameHudVisibility>,
  /// Marks of the last drawn frame; `None` before the first.
  drawn: Mutex<Option<GameViewMarks>>,
}

impl GameViewProvider {
  /// Creates the player's lens, for the world's camera before the first loop frame.
  pub(crate) fn create_lens() -> WorldHostCamera {
    WorldHostCamera {
      field_of_view: PlayerLens::FIELD_OF_VIEW,
      near: PlayerLens::NEAR,
      ..WorldHostCamera::default()
    }
  }

  pub(crate) fn new(
    snapshots: Arc<LoopSnapshots<GameFrame>>,
    camera_manager: Arc<GameCameraManager>,
    lens: WorldHostCamera,
  ) -> Self {
    Self {
      snapshots,
      camera_manager,
      lens,
      player_hud: None,
      hud_visibility: Arc::default(),
      drawn: Mutex::new(None),
    }
  }

  /// Adds the first-person hands and weapon of `player_hud`, drawn while `hud_visibility` shows them.
  pub(crate) fn with_player_hud(self, player_hud: Arc<GamePlayerHud>, hud_visibility: Arc<GameHudVisibility>) -> Self {
    Self {
      player_hud: Some(player_hud),
      hud_visibility,
      ..self
    }
  }

  /// Returns the camera to draw at `now`, with the actor view's effects and the jump since the previous drawn frame.
  pub(crate) fn get_camera(&self, read: &LoopRead<GameFrame>, now: Instant) -> GameDrawnCamera {
    let mut drawn: MutexGuard<'_, Option<GameViewMarks>> = self.drawn.lock().unwrap_or_else(PoisonError::into_inner);

    self.camera_manager.get_drawn_camera(read, now, &mut drawn)
  }

  /// Returns the world's time of day at `read`, interpolated one tick behind, or held at the latest tick while the loop
  /// stands still.
  pub(crate) fn get_clock(&self, read: &LoopRead<GameFrame>) -> WorldHostClock {
    if read.is_paused {
      return WorldHostClock {
        time: read.latest.state.time_of_day,
        rate: 0.0,
      };
    }

    WorldHostClock {
      time: GameFrame::blend_time_of_day(&read.previous, &read.latest, read.alpha),
      rate: read.latest.state.time_factor,
    }
  }
}

impl WorldViewProvider for GameViewProvider {
  /// Returns the view at `now`, or the initial lens on the viewport's clock before the first loop frame.
  fn read(&self, now: Instant) -> WorldHostView {
    let Some(read): Option<LoopRead<GameFrame>> = self.snapshots.read(now) else {
      return WorldHostView {
        camera: self.lens,
        clock: None,
        pause: None,
        jump: None,
        cut: 0,
        fade: 0.0,
      };
    };
    let GameDrawnCamera {
      camera,
      teleport,
      cut,
      fade,
      magnification,
    } = self.get_camera(&read, now);
    // A free camera shows no hands, and the player may hide them.
    let first_person_field_of_view: Option<f32> = self
      .player_hud
      .as_ref()
      .filter(|_| !self.camera_manager.is_free() && self.hud_visibility.is_shown(GameHudPart::Weapon))
      .and_then(|hud| hud.get_field_of_view(&read.latest.state));

    WorldHostView {
      camera: WorldHostCamera {
        position: camera.position,
        forward: camera.get_forward(),
        up: camera.get_up(),
        field_of_view: PlayerLens::magnify(self.lens.field_of_view, magnification),
        first_person_field_of_view,
        ..self.lens
      },
      clock: Some(self.get_clock(&read)),
      // As X-Ray's `Device.Pause` stops timers and emitters, a paused loop stops the shown world, and each step
      // advances it by a tick.
      pause: read.held_at.map(|at| WorldHostPause { at }),
      // The world uses the declared jump instead of guessing one from the camera.
      jump: teleport.map(|teleport| match teleport {
        TeleportKind::Snap => CameraJump::Snap,
        TeleportKind::Cut => CameraJump::Cut,
      }),
      cut,
      fade,
    }
  }

  /// Returns true, since every jump of the view is declared; undeclared movement, however fast, is continuous.
  fn declares_jumps(&self) -> bool {
    true
  }
}
