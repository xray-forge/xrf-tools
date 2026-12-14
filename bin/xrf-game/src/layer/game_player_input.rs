use std::time::Duration;

use xrf_game_contract::MovementInputKind;
use xrf_game_movement::{MovementCommand, MovementInput};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};

use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_held::GamePlayerHeld;
use crate::layer::game_player_situation::GamePlayerSituation;

/// Player layer input handling for events no layer above kept. Following the actor, the mouse turns the control
/// rotation and bound keys become movement commands, sent nothing while the loop is held; with a free camera, the mouse
/// turns it, keys fly it, the wheel sets speed and Escape ends the flight. Every actor key release is sent only when
/// the actor holds a key as the loop took it (`GamePlayerHeld`), so releases while standing send and record nothing.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerInput {
  /// Whether the loop was held at the last update.
  was_held: bool,
  /// Whether the view followed a free camera at the last update.
  was_free: bool,
  /// Whether the loop replayed at the last update.
  was_replaying: bool,
  /// Platform time of the last offered event, stamping its own releases.
  last_at: Duration,
  /// Actor input as play knows it.
  held: GamePlayerHeld,
}

impl GamePlayerInput {
  /// Takes `event`, read by the bindings as `command`, in `situation`, adding its effects to `acts`.
  pub(crate) fn take(
    &mut self,
    event: &PlatformEvent,
    command: Option<MovementCommand>,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputReply {
    self.last_at = event.at;

    if situation.camera_manager.is_free() {
      return Self::fly(event, command, situation, acts);
    }

    // The mouse turns the control rotation at once, which the next drawn frame faces; held, the camera stands still.
    if let PlatformEventKind::MouseMoved { dx, dy, .. } = event.kind {
      if !situation.is_held {
        situation
          .camera_manager
          .get_control_rotation()
          .turn(dx, dy, situation.sensitivity);
      }

      return GameInputReply::Handled;
    }

    match command {
      None => return GameInputReply::Unhandled,
      // Held, nothing reaches the loop.
      Some(_) if situation.is_held => {}
      // A lost focus lets every key go, as any other release.
      Some(MovementCommand::Input(MovementInput {
        at,
        kind: MovementInputKind::ReleaseAll,
      })) => self.release_actor(at, situation, acts),
      Some(command) => acts.push(GamePlayerAct::Send(command)),
    }

    GameInputReply::Handled
  }

  /// Releases held input at `at` after a seize or window input going off: the free camera's keys while flying, else the
  /// actor's when it holds any.
  pub(crate) fn release(&mut self, at: Duration, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    if situation.camera_manager.is_free() {
      situation
        .camera_manager
        .press_free(MovementInputKind::ReleaseAll, situation.now);
    } else {
      self.release_actor(at, situation, acts);
    }
  }

  /// Updates for a frame in `situation`: releases actor keys when a flight, hold or replay end just began, since their
  /// releases would not reach the loop. Sends the control rotation when changed while following the actor with the loop
  /// running.
  pub(crate) fn update(&mut self, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    let is_free: bool = situation.camera_manager.is_free();
    let is_flight_begun: bool = is_free && !self.was_free;
    let is_hold_begun: bool = situation.is_held && !self.was_held;
    let is_replay_ended: bool = self.was_replaying && !situation.is_replaying;

    // Taken by the tick the loop next takes, so the actor stops where the flight or the hold begins.
    if is_flight_begun || is_hold_begun || is_replay_ended {
      self.release_actor(self.last_at, situation, acts);
    }

    self.was_free = is_free;
    self.was_held = situation.is_held;
    self.was_replaying = situation.is_replaying;

    // The view already faces the control rotation the render thread reads; the simulation is sent it whole, once a
    // frame.
    if !situation.is_held
      && !is_free
      && let Some(heading) = situation.camera_manager.get_control_rotation().take_changed()
    {
      acts.push(GamePlayerAct::Send(MovementCommand::Face(heading)));
    }
  }

  /// Records `command`, taken when the latest frame stood at `tick`, until a frame shows it taken.
  pub(crate) fn note_sent(&mut self, command: &MovementCommand, tick: u64) {
    if let MovementCommand::Input(input) = command {
      self.held.note(input.kind, tick);
    }
  }

  /// Takes `event` during free flight: Escape ends it through the console line, the mouse turns, the wheel scales speed
  /// and movement keys fly; other bound keys are kept and ignored.
  fn fly(
    event: &PlatformEvent,
    command: Option<MovementCommand>,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputReply {
    match event.kind {
      PlatformEventKind::Key {
        scancode: PlatformScancode::ESCAPE,
        is_down: true,
        is_repeat: false,
      } => acts.push(GamePlayerAct::RunConsole(GameCameraCommands::LEAVE)),
      PlatformEventKind::MouseMoved { dx, dy, .. } => {
        situation
          .camera_manager
          .turn_free(dx, dy, situation.sensitivity, situation.now);
      }
      PlatformEventKind::MouseWheel { dy, .. } => situation.camera_manager.scale_free_speed(dy, situation.now),
      _ => match command {
        Some(MovementCommand::Input(input)) => situation.camera_manager.press_free(input.kind, situation.now),
        Some(_) => {}
        None => return GameInputReply::Unhandled,
      },
    }

    GameInputReply::Handled
  }

  /// Sends a release of every actor key at `at`, when it holds any.
  fn release_actor(&mut self, at: Duration, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    if self.held.is_any_held(situation.taken) {
      acts.push(GamePlayerAct::Send(MovementCommand::Input(MovementInput {
        at,
        kind: MovementInputKind::ReleaseAll,
      })));
    }
  }
}
