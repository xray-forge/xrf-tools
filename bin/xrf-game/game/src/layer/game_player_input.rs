use std::time::Duration;

use xrf_game_movement::{MovementCommand, MovementInput, MovementInputKind};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};

use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::layer::game_input_fate::GameInputFate;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_held::GamePlayerHeld;
use crate::layer::game_player_situation::GamePlayerSituation;

/// What the player's layer makes of the input no layer over it kept, apart from the window it comes through. While the
/// view follows the actor, the mouse turns the look and the keys bound become the loop's movement commands, the look
/// sent whole once a frame it changed; while the loop is held nothing is sent. While a free camera flies, the mouse
/// turns it, the keys bound fly it, the wheel sets its speed and Escape ends the flight, held or not, and the actor is
/// sent nothing.
///
/// Every release of the actor's keys it decides on, whichever path asks it (a hold beginning, a flight beginning, a
/// layer seizing the keyboard, the window's input going off, a lost focus, a replay ending), is sent only where the
/// actor holds a key as the loop took it (`GamePlayerHeld`), so a release while standing sends and records nothing.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerInput {
  /// Whether the loop was held when the input last moved on.
  was_held: bool,
  /// Whether the view followed the free camera when the input last moved on.
  was_free: bool,
  /// Whether the loop replayed a recording when the input last moved on.
  was_replaying: bool,
  /// When the last event offered to it came, on the platform's clock: what a release it sends of its own is stamped.
  last_at: Duration,
  /// What the actor holds as play knows it, which every release reads.
  held: GamePlayerHeld,
}

impl GamePlayerInput {
  /// Takes `event`, which the keys bound read as `command`, none for one they do not read, in `situation`, adding what
  /// it asks of play to `acts`.
  pub(crate) fn take(
    &mut self,
    event: &PlatformEvent,
    command: Option<MovementCommand>,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputFate {
    self.last_at = event.at;

    if situation.viewpoint.is_free() {
      return Self::fly(event, command, situation, acts);
    }

    // The mouse turns the look at once, which the next drawn frame faces; held, the camera stands still.
    if let PlatformEventKind::MouseMoved { dx, dy, .. } = event.kind {
      if !situation.is_held {
        situation.viewpoint.get_look().turn(dx, dy, situation.sensitivity);
      }

      return GameInputFate::Kept;
    }

    match command {
      None => return GameInputFate::Passed,
      // Held, nothing reaches the loop.
      Some(_) if situation.is_held => {}
      // A lost focus lets every key go, as any other release.
      Some(MovementCommand::Input(MovementInput {
        at,
        kind: MovementInputKind::ReleaseAll,
      })) => self.release_actor(at, situation, acts),
      Some(command) => acts.push(GamePlayerAct::Send(command)),
    }

    GameInputFate::Kept
  }

  /// Lets go of what is held at `at`, a layer over it having seized the keyboard and the mouse or the window's input
  /// gone off: the free camera's keys while one flies, which flies on standing; else the actor's, where it holds any.
  pub(crate) fn release(&mut self, at: Duration, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    if situation.viewpoint.is_free() {
      situation
        .viewpoint
        .press_free(MovementInputKind::ReleaseAll, situation.now);
    } else {
      self.release_actor(at, situation, acts);
    }
  }

  /// Moves on a frame in `situation`: the actor's keys are let go where a flight, a hold or the end of a replay just
  /// began, as no release of a key held then reaches the loop (the flight takes them, the hold sends nothing, the
  /// replay held keys of its own), and the look is sent once it changed while the actor's view is followed and the
  /// loop runs.
  pub(crate) fn update(&mut self, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    let is_free: bool = situation.viewpoint.is_free();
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

    // The view already faces the look the render thread reads; the simulation is sent it whole, once a frame.
    if !situation.is_held
      && !is_free
      && let Some(heading) = situation.viewpoint.get_look().take_changed()
    {
      acts.push(GamePlayerAct::Send(MovementCommand::Face(heading)));
    }
  }

  /// Notes `command`, which the loop took into its channel once its latest frame stood at `tick`: what the actor holds
  /// is read with it until a frame shows it taken.
  pub(crate) fn note_sent(&mut self, command: &MovementCommand, tick: u64) {
    if let MovementCommand::Input(input) = command {
      self.held.note(input.kind, tick);
    }
  }

  /// Takes `event` while a free camera flies: Escape ends the flight through the console's line, the mouse turns it,
  /// the wheel scales its speed and the keys bound to movement fly it; a key bound otherwise is kept and does nothing.
  fn fly(
    event: &PlatformEvent,
    command: Option<MovementCommand>,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputFate {
    match event.kind {
      PlatformEventKind::Key {
        scancode: PlatformScancode::ESCAPE,
        is_down: true,
        is_repeat: false,
      } => acts.push(GamePlayerAct::RunConsole(GameCameraCommands::LEAVE)),
      PlatformEventKind::MouseMoved { dx, dy, .. } => {
        situation
          .viewpoint
          .turn_free(dx, dy, situation.sensitivity, situation.now);
      }
      PlatformEventKind::MouseWheel { dy, .. } => situation.viewpoint.scale_free_speed(dy, situation.now),
      _ => match command {
        Some(MovementCommand::Input(input)) => situation.viewpoint.press_free(input.kind, situation.now),
        Some(_) => {}
        None => return GameInputFate::Passed,
      },
    }

    GameInputFate::Kept
  }

  /// Sends the loop the command letting every key of the actor go at `at`, where it holds any.
  fn release_actor(&mut self, at: Duration, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    if self.held.is_any_held(situation.taken) {
      acts.push(GamePlayerAct::Send(MovementCommand::Input(MovementInput {
        at,
        kind: MovementInputKind::ReleaseAll,
      })));
    }
  }
}
