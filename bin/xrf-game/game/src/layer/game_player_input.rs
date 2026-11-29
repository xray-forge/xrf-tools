use std::time::Duration;

use xrf_game_movement::{MovementCommand, MovementInput, MovementInputKind, MovementInputState};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};

use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::layer::game_input_fate::GameInputFate;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_situation::GamePlayerSituation;

/// What the player's layer makes of the input no layer over it kept, apart from the window it comes through. While the
/// view follows the actor, the mouse turns the look and the keys bound become the loop's movement commands, the look
/// sent whole once a frame it changed; while the loop is held nothing is sent and the keys held are let go as the hold
/// begins. While a free camera flies, the mouse turns it, the keys bound fly it, the wheel sets its speed and Escape
/// ends the flight, held or not, and the actor is sent nothing: only the keys it held as the flight began are let go,
/// so a flight begun standing sends and records nothing.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerInput {
  /// Whether the loop was held when the input last moved on.
  was_held: bool,
  /// Whether the view followed the free camera when the input last moved on.
  was_free: bool,
  /// When the last event offered to it came, on the platform's clock: what a release it sends of its own is stamped.
  last_at: Duration,
  /// What the actor was last sent as held, which a flight beginning lets go of.
  held: MovementInputState,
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
      Some(command) => {
        if !situation.is_held {
          self.send(command, acts);
        }

        GameInputFate::Kept
      }
      None => GameInputFate::Passed,
    }
  }

  /// Lets go of what is held at `at`, a layer over it having seized the keyboard and the mouse or the window's input
  /// gone off: the free camera's keys while one flies, which flies on standing; else the actor's, sent to the loop only
  /// where it holds any, so a release while standing sends and records nothing.
  pub(crate) fn release(&mut self, at: Duration, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    if situation.viewpoint.is_free() {
      situation
        .viewpoint
        .press_free(MovementInputKind::ReleaseAll, situation.now);
    } else if self.held.is_any_held() {
      self.send(Self::create_release(at), acts);
    }
  }

  /// Moves on a frame in `situation`: a flight just begun lets go of the keys the actor held, a hold just begun lets go
  /// of them where no flight runs, and the look is sent once it changed while the actor's view is followed and the
  /// loop runs.
  pub(crate) fn update(&mut self, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    let is_free: bool = situation.viewpoint.is_free();

    // As the console's opening lets them go, so the actor stops where the flight begins rather than walking on.
    if is_free && !self.was_free && self.held.is_any_held() {
      self.send(Self::create_release(self.last_at), acts);
    }

    // The keys held as the hold begins are let go, taken by the tick the loop next takes, so no move carries on after.
    if situation.is_held && !self.was_held && !is_free {
      self.send(Self::create_release(self.last_at), acts);
    }

    self.was_free = is_free;
    self.was_held = situation.is_held;

    // The view already faces the look the render thread reads; the simulation is sent it whole, once a frame.
    if !situation.is_held
      && !is_free
      && let Some(heading) = situation.viewpoint.get_look().take_changed()
    {
      self.send(MovementCommand::Face(heading), acts);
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

  /// Sends the actor `command`, noting what it holds from it.
  fn send(&mut self, command: MovementCommand, acts: &mut Vec<GamePlayerAct>) {
    if let MovementCommand::Input(input) = command {
      self.held.apply(input.kind);
    }

    acts.push(GamePlayerAct::Send(command));
  }

  /// The loop's command letting every key go at `at`, as a layer seizing the keyboard asks.
  fn create_release(at: Duration) -> MovementCommand {
    MovementCommand::Input(MovementInput {
      at,
      kind: MovementInputKind::ReleaseAll,
    })
  }
}
