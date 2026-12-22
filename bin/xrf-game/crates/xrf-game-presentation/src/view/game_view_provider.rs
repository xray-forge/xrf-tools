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

/// Game loop frames as the world draws them, read at each render frame start. The camera follows `GameCameraManager`:
/// the actor view faces the current control rotation without delay and is interpolated a tick behind, while a free
/// camera is where its flight is at the frame instant. The day and other drawn state also blend a tick behind; while
/// the loop stands still the actor view and day hold at the latest tick, the world it shows pauses with it (its
/// weather, wind, effects and sound), and a free camera flies on. One is made for each level shown, and declares each
/// frame's jump since the frame it drew before, its first a cut, which the world's view answers.
pub(crate) struct GameViewProvider {
  snapshots: Arc<LoopSnapshots<GameFrame>>,
  camera_manager: Arc<GameCameraManager>,
  /// Camera lens, whose pose is replaced each frame.
  lens: WorldHostCamera,
  /// The player's first-person hands and weapon, whose lens the view draws them through while it is on the actor;
  /// `None` draws none.
  player_hud: Option<Arc<GamePlayerHud>>,
  /// What of the HUD shows, the hands and weapon among it.
  hud_visibility: Arc<GameHudVisibility>,
  /// What the last frame drawn stood on; `None` before the first.
  drawn: Mutex<Option<GameViewMarks>>,
}

impl GameViewProvider {
  /// Creates the camera a game's world is drawn through before its first frame poses it: the player's lens.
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

  /// The same provider drawing the player's first-person hands and weapon through `player_hud`'s lens, while
  /// `hud_visibility` shows them.
  pub(crate) fn with_player_hud(self, player_hud: Arc<GamePlayerHud>, hud_visibility: Arc<GameHudVisibility>) -> Self {
    Self {
      player_hud: Some(player_hud),
      hud_visibility,
      ..self
    }
  }

  /// Returns the view camera as drawn at `now` by the view target, with the actor view's camera effects and the jump
  /// since the frame drawn before.
  pub(crate) fn get_camera(&self, read: &LoopRead<GameFrame>, now: Instant) -> GameDrawnCamera {
    let mut drawn: MutexGuard<'_, Option<GameViewMarks>> = self.drawn.lock().unwrap_or_else(PoisonError::into_inner);

    self.camera_manager.get_drawn_camera(read, now, &mut drawn)
  }

  /// Returns the world day at `read`: blended a tick behind at the latest factor, or held at the latest tick at zero
  /// rate while the loop stands still.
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
  /// Uses the given lens camera and the viewport clock before the first loop frame.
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
    } = self.get_camera(&read, now);
    // The hands are the actor's own: a free camera looks on without them, and the player may hide them.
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
        first_person_field_of_view,
        ..self.lens
      },
      clock: Some(self.get_clock(&read)),
      // As X-Ray's `Device.Pause` holds the timers and every emitter: a loop standing still holds the world it shows,
      // and each step moves it on by a tick.
      pause: read.held_at.map(|at| WorldHostPause { at }),
      // The world answers the jump the game declares, in place of guessing one from the camera.
      jump: teleport.map(|teleport| match teleport {
        TeleportKind::Snap => CameraJump::Snap,
        TeleportKind::Cut => CameraJump::Cut,
      }),
      cut,
      fade,
    }
  }

  /// Every jump of the view is the game's to declare: a teleport, a level entered, a load, the free camera stood
  /// elsewhere or left. Everything else, a flick of the look or a fast flight, only moves.
  fn declares_jumps(&self) -> bool {
    true
  }
}
