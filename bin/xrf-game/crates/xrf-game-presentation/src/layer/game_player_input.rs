use std::mem;
use std::time::Duration;

use xrf_game_command::{CommandDeclaration, CommandNoArguments};
use xrf_game_contract::{MovementInputKind, WeaponCommand};
use xrf_game_inventory::InventoryCommand;
use xrf_game_movement::MovementInput;
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_game_server::GameNoclipCommand;
use xrf_game_state::GameControl;

use crate::console::commands::camera::game_camera_free_command::{GameCameraFreeArguments, GameCameraFreeCommand};
use crate::input::game_binding_press::GameBindingPress;
use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_held::GamePlayerHeld;
use crate::layer::game_player_situation::GamePlayerSituation;
use crate::layer::game_player_taken::GamePlayerTaken;

/// Turns events no layer above kept into the player's input.
///
/// While the view follows the actor, the mouse turns the control rotation, the wheel zooms the sight aimed through and
/// bound keys become commands. With a free camera, the mouse turns it, movement keys fly it, the wheel sets its speed
/// and Escape ends the flight.
///
/// While the player is held, their keys are dropped, as in X-Ray. Keys already down when the hold begins are released,
/// and stay so until pressed again.
///
/// A release is sent only for what is held: the actor's keys as the loop took them (`GamePlayerHeld`), and the trigger
/// and sights as last sent. Input held by an opened or restored save, or by an ended replay, is released too, since
/// nobody presses it.
#[derive(Debug, Default)]
pub struct GamePlayerInput {
  /// Whether the player was held at the last look.
  was_held: bool,
  /// Whether the view followed a free camera at the last look.
  was_free: bool,
  /// Whether the loop replayed at the last look.
  was_replaying: bool,
  /// Count of restores at the last look (`GamePlayerTaken::restores`); `None` without a game.
  restores: Option<u64>,
  /// Platform time of the last event, used for releases this type sends itself.
  last_at: Duration,
  /// Keys the actor holds.
  held: GamePlayerHeld,
  /// Whether the trigger was last sent pressed.
  is_trigger_held: bool,
  /// Whether the sights were last sent raised.
  is_sights_held: bool,
  /// Part of a notch that the wheel turned while the sights are held, from -1 to 1.
  wheel: f32,
}

impl GamePlayerInput {
  /// Handles `event`, which the bindings read as `press`, adding its effects to `acts`.
  pub fn take(
    &mut self,
    event: &PlatformEvent,
    press: Option<GameBindingPress>,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputReply {
    self.last_at = event.at;
    // This runs before the event, whose key release a beginning hold would drop.
    self.follow(situation, acts);

    // Losing focus releases every key, as a seize does.
    if let Some(GameBindingPress::Movement(MovementInput {
      at,
      kind: MovementInputKind::ReleaseAll,
    })) = press
    {
      self.release(at, situation, acts);

      return GameInputReply::Handled;
    }

    if situation.camera_manager.is_free()
      && Self::fly(event, press.as_ref(), situation, acts) == GameInputReply::Handled
    {
      return GameInputReply::Handled;
    }

    // The next drawn frame already uses the turned rotation. A held player's camera stands still.
    if let PlatformEventKind::MouseMoved { dx, dy, .. } = event.kind {
      if !situation.is_held {
        situation.camera_manager.get_control_rotation().turn(
          dx,
          dy,
          // What is seen moves across the view as fast through a sight as without one.
          situation.sensitivity / situation.camera_manager.get_magnification(),
        );
      }

      return GameInputReply::Handled;
    }

    if let PlatformEventKind::MouseWheel { dy, .. } = event.kind
      && self.is_sights_held
    {
      return self.zoom(dy, situation, acts);
    }

    press.map_or(GameInputReply::Unhandled, |press| self.press(press, situation, acts))
  }

  /// Zooms the sight by a step for each whole notch of the wheel, which turned by `notches`. A smooth wheel or a
  /// trackpad turns by parts of one.
  fn zoom(
    &mut self,
    notches: f32,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputReply {
    if self.wheel * notches < 0.0 {
      self.wheel = 0.0;
    }

    self.wheel += notches;

    while self.wheel.abs() >= 1.0 {
      let is_in: bool = self.wheel > 0.0;

      self.wheel -= self.wheel.signum();
      self.press(GameBindingPress::Weapon(WeaponCommand::Zoom { is_in }), situation, acts);
    }

    GameInputReply::Handled
  }

  /// Handles the bound key `press`, dropping it while the player is held and leaving the overlay's keys to it.
  fn press(
    &mut self,
    press: GameBindingPress,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputReply {
    let inventory = |command: InventoryCommand| GamePlayerAct::Control(GameControl::Inventory(command));

    match press {
      GameBindingPress::Screenshot
      | GameBindingPress::QuickSave
      | GameBindingPress::QuickLoad
      | GameBindingPress::Pause => return GameInputReply::Unhandled,
      // A held loop would take all of these at once when it runs again.
      _ if situation.is_held => {}
      GameBindingPress::Movement(input) => acts.push(GamePlayerAct::Control(GameControl::Input(input))),
      // The key runs the console line, so the check for a development run applies to it.
      GameBindingPress::Noclip => match GameNoclipCommand::create_line(&CommandNoArguments {}) {
        Ok(line) => acts.push(GamePlayerAct::RunConsole(line)),
        Err(refusal) => log::error!("The noclip key's line is refused: {refusal}"),
      },
      GameBindingPress::Weapon(WeaponCommand::Fire { is_down: false }) => self.release_trigger(acts),
      GameBindingPress::Weapon(WeaponCommand::Aim { is_down: false }) => self.release_sights(acts),
      GameBindingPress::Weapon(command) => acts.push(GamePlayerAct::Control(GameControl::Weapon(command))),
      GameBindingPress::Inventory => acts.push(GamePlayerAct::OpenInventory),
      GameBindingPress::Use => acts.push(GamePlayerAct::Control(GameControl::Use)),
      GameBindingPress::Drop => acts.push(inventory(InventoryCommand::DropActive)),
      GameBindingPress::Slots(slots) => acts.push(inventory(InventoryCommand::Activate { slots })),
      GameBindingPress::QuickUse(slot) => acts.push(inventory(InventoryCommand::UseQuick { slot })),
    }

    GameInputReply::Handled
  }

  /// Releases held input at `at`, when its own releases will never arrive: after a seize, a lost focus or window input
  /// turned off.
  ///
  /// It releases the trigger and the sights, and the free camera's keys in flight or else the actor's.
  pub(crate) fn release(&mut self, at: Duration, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    self.release_weapon(acts);

    if situation.camera_manager.is_free() {
      situation
        .camera_manager
        .press_free(MovementInputKind::ReleaseAll, situation.now);
    } else {
      self.release_actor(at, situation, acts);
    }
  }

  /// Updates for a frame: follows changes of `situation`, then sends a changed control rotation.
  ///
  /// The rotation is sent only while the view follows the actor and the player is not held.
  pub fn update(&mut self, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    self.follow(situation, acts);

    // The view already uses the rotation; the simulation receives the whole heading once a frame.
    if !situation.is_held
      && !situation.camera_manager.is_free()
      && let Some(heading) = situation.camera_manager.get_control_rotation().take_changed()
    {
      acts.push(GamePlayerAct::Control(GameControl::Face(heading)));
    }
  }

  /// Follows changes of `situation` since the last look, at each event and frame.
  ///
  /// When a flight or a hold begins, it releases the actor's keys, and for a hold also the trigger and the sights,
  /// whose own releases would not reach the loop. It releases all three when play continues from a state that may hold
  /// them: a new game, a restored save or an ended replay.
  fn follow(&mut self, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    let is_free: bool = situation.camera_manager.is_free();
    let is_flight_begun: bool = is_free && !self.was_free;
    let is_hold_begun: bool = situation.is_held && !self.was_held;
    let restores: Option<u64> = situation.taken.map(|taken| taken.restores);
    let is_replaced: bool = restores.is_some() && restores != self.restores;
    let taken_over: Option<GamePlayerTaken> = situation
      .taken
      .filter(|_| !situation.is_replaying && (is_replaced || self.was_replaying));

    if is_replaced {
      self.held.forget();
    }

    // Inputs sent since then still need their own releases, so they are kept.
    if let Some(taken) = taken_over {
      self.is_trigger_held |= taken.is_trigger_held;
      self.is_sights_held |= taken.is_sights_held;
    }

    // The next tick takes the release, so the actor stops where the flight or the hold begins.
    if is_flight_begun || is_hold_begun || taken_over.is_some() {
      self.release_actor(self.last_at, situation, acts);
    }

    if is_hold_begun || taken_over.is_some() {
      self.release_weapon(acts);
    }

    self.was_free = is_free;
    self.was_held = situation.is_held;
    self.was_replaying = situation.is_replaying;
    self.restores = restores;
  }

  /// Records the keys `control` presses, sent when the latest frame was at `tick`.
  pub(crate) fn note_sent(&mut self, control: &GameControl, tick: u64) {
    match control {
      GameControl::Input(input) => self.held.note(input.kind, tick),
      GameControl::Weapon(WeaponCommand::Fire { is_down: true }) => self.is_trigger_held = true,
      GameControl::Weapon(WeaponCommand::Aim { is_down: true }) => {
        self.is_sights_held = true;
        self.wheel = 0.0;
      }
      _ => {}
    }
  }

  /// Handles `event` during a free camera flight; keys the flight does not use return `Unhandled`.
  ///
  /// Escape ends the flight by the line `camera free off`, and the noclip key is kept but ignored. The line is a
  /// development command, as is every way to start a flight, so it is always accepted here.
  fn fly(
    event: &PlatformEvent,
    press: Option<&GameBindingPress>,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputReply {
    match event.kind {
      PlatformEventKind::Key {
        scancode: PlatformScancode::ESCAPE,
        is_down: true,
        is_repeat: false,
      } => match GameCameraFreeCommand::create_line(&GameCameraFreeArguments { switch: Some(false) }) {
        Ok(line) => acts.push(GamePlayerAct::RunConsole(line)),
        Err(refusal) => log::error!("Escape's line ending the free camera's flight is refused: {refusal}"),
      },
      PlatformEventKind::MouseMoved { dx, dy, .. } => {
        situation
          .camera_manager
          .turn_free(dx, dy, situation.sensitivity, situation.now);
      }
      PlatformEventKind::MouseWheel { dy, .. } => situation.camera_manager.scale_free_speed(dy, situation.now),
      _ => match press {
        Some(GameBindingPress::Movement(input)) => situation.camera_manager.press_free(input.kind, situation.now),
        Some(GameBindingPress::Noclip) => {}
        _ => return GameInputReply::Unhandled,
      },
    }

    GameInputReply::Handled
  }

  /// Sends the release of every actor key at `at`, when any is held.
  fn release_actor(&mut self, at: Duration, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    if self.held.is_any_held(situation.taken) {
      acts.push(GamePlayerAct::Control(GameControl::Input(MovementInput {
        at,
        kind: MovementInputKind::ReleaseAll,
      })));
    }
  }

  /// Sends the release of everything held of the weapon, when the trigger or the sights are. A throw that is held back
  /// is not let go by it.
  fn release_weapon(&mut self, acts: &mut Vec<GamePlayerAct>) {
    let is_trigger_held: bool = mem::take(&mut self.is_trigger_held);
    let is_sights_held: bool = mem::take(&mut self.is_sights_held);

    if is_trigger_held || is_sights_held {
      acts.push(GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::ReleaseAll)));
    }
  }

  /// Sends the release of the trigger, when held.
  fn release_trigger(&mut self, acts: &mut Vec<GamePlayerAct>) {
    if mem::take(&mut self.is_trigger_held) {
      acts.push(GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::Fire {
        is_down: false,
      })));
    }
  }

  /// Sends the release of the sights, when held.
  fn release_sights(&mut self, acts: &mut Vec<GamePlayerAct>) {
    if mem::take(&mut self.is_sights_held) {
      acts.push(GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::Aim {
        is_down: false,
      })));
    }
  }
}
