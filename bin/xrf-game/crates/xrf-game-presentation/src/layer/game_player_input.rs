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

/// Player layer input handling for events no layer above kept. Following the actor, the mouse turns the control
/// rotation and bound keys become the player's commands; with a free camera, the mouse turns it, movement keys fly it,
/// the wheel sets speed and Escape ends the flight. While the player is held every key of theirs is dropped, as X-Ray
/// drops them, and those down as the hold begins are let go, staying so until pressed again. A release is sent only for
/// what is held: the actor's keys as the loop took them (`GamePlayerHeld`), the trigger and the sights as last sent, so
/// any other release sends and records nothing. What a save opened or put in place, or a replay ended, holds down is
/// let go, as nobody presses it.
#[derive(Debug, Default)]
pub struct GamePlayerInput {
  /// Whether the player was held when last looked at.
  was_held: bool,
  /// Whether the view followed a free camera when last looked at.
  was_free: bool,
  /// Whether the loop replayed when last looked at.
  was_replaying: bool,
  /// The loads the loop had put in place when last looked at (`GamePlayerTaken::restores`); `None` without a game.
  restores: Option<u64>,
  /// Platform time of the last offered event, stamping its own releases.
  last_at: Duration,
  /// Actor input as play knows it.
  held: GamePlayerHeld,
  /// Whether the loop was last sent the trigger pressed.
  is_trigger_held: bool,
  /// Whether the loop was last sent the sights raised.
  is_sights_held: bool,
}

impl GamePlayerInput {
  /// Takes `event`, read by the bindings as `press`, in `situation`, adding its effects to `acts`.
  pub fn take(
    &mut self,
    event: &PlatformEvent,
    press: Option<GameBindingPress>,
    situation: &GamePlayerSituation<'_>,
    acts: &mut Vec<GamePlayerAct>,
  ) -> GameInputReply {
    self.last_at = event.at;
    // Before the event, whose release the hold would drop.
    self.follow(situation, acts);

    // A lost focus lets every key go, as a seize does.
    if let Some(GameBindingPress::Movement(MovementInput {
      at,
      kind: MovementInputKind::ReleaseAll,
    })) = press
    {
      self.release(at, situation, acts);

      return GameInputReply::Handled;
    }

    if situation.camera_manager.is_free() && Self::fly(event, press, situation, acts) == GameInputReply::Handled {
      return GameInputReply::Handled;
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

    press.map_or(GameInputReply::Unhandled, |press| self.press(press, situation, acts))
  }

  /// Takes the bound key `press`: the player's, dropped while they are held, or the overlay's, left to it.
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
      // Held, nothing reaches the loop, which would take it all at once as it runs again.
      _ if situation.is_held => {}
      GameBindingPress::Movement(input) => acts.push(GamePlayerAct::Control(GameControl::Input(input))),
      // Its console line, so the development command's gate holds the key as it holds the line typed.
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
      GameBindingPress::Slot(slot) => acts.push(inventory(InventoryCommand::Activate { slot })),
      GameBindingPress::QuickUse(slot) => acts.push(inventory(InventoryCommand::UseQuick { slot })),
    }

    GameInputReply::Handled
  }

  /// Releases held input at `at` after a seize, a lost focus or window input going off, since its own releases never
  /// arrive: the trigger and the sights, and the free camera's keys while flying, else the actor's.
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

  /// Updates for a frame in `situation`: follows what changed since the last look, then sends the control rotation when
  /// changed while following the actor with the loop running.
  pub fn update(&mut self, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    self.follow(situation, acts);

    // The view already faces the control rotation the render thread reads; the simulation is sent it whole, once a
    // frame.
    if !situation.is_held
      && !situation.camera_manager.is_free()
      && let Some(heading) = situation.camera_manager.get_control_rotation().take_changed()
    {
      acts.push(GamePlayerAct::Control(GameControl::Face(heading)));
    }
  }

  /// Follows `situation` from the last look, at each event and frame, so no key is dropped before what dropped it is
  /// seen: releases the actor's keys where a flight or a hold began, and with a hold the trigger and the sights, since
  /// their own releases would not reach the loop; and all three where play is taken over from a state that may hold
  /// them with nobody pressing: a game begun, a load put in place, or a replay ended, whose keys are its own until
  /// then.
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

    // Beside what was sent since, which that state may not hold yet and whose own release must still go.
    if let Some(taken) = taken_over {
      self.is_trigger_held |= taken.is_trigger_held;
      self.is_sights_held |= taken.is_sights_held;
    }

    // Taken by the tick the loop next takes, so the actor stops where the flight or the hold begins.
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

  /// Records what `control` holds down, taken into the loop's channel when the latest frame stood at `tick`: the
  /// actor's keys until a frame shows them taken, the trigger and the sights until let go.
  pub(crate) fn note_sent(&mut self, control: &GameControl, tick: u64) {
    match control {
      GameControl::Input(input) => self.held.note(input.kind, tick),
      GameControl::Weapon(WeaponCommand::Fire { is_down: true }) => self.is_trigger_held = true,
      GameControl::Weapon(WeaponCommand::Aim { is_down: true }) => self.is_sights_held = true,
      _ => {}
    }
  }

  /// Takes `event` during free flight: Escape ends it through the `camera free off` line, the mouse turns, the wheel
  /// scales speed, movement keys fly and the noclip key is kept and ignored; any other key is not the flight's. A
  /// flight starts only from the camera group's `Development` verbs, which the View menu runs, or from the bridge's
  /// free pose, a development run's, so Escape sends that line only in a flight a development command or the tools
  /// began.
  fn fly(
    event: &PlatformEvent,
    press: Option<GameBindingPress>,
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

  /// Sends a release of every actor key at `at`, when it holds any.
  fn release_actor(&mut self, at: Duration, situation: &GamePlayerSituation<'_>, acts: &mut Vec<GamePlayerAct>) {
    if self.held.is_any_held(situation.taken) {
      acts.push(GamePlayerAct::Control(GameControl::Input(MovementInput {
        at,
        kind: MovementInputKind::ReleaseAll,
      })));
    }
  }

  /// Sends the release of the trigger and of the sights, each where held.
  fn release_weapon(&mut self, acts: &mut Vec<GamePlayerAct>) {
    self.release_trigger(acts);
    self.release_sights(acts);
  }

  /// Sends the trigger's release, when it is held.
  fn release_trigger(&mut self, acts: &mut Vec<GamePlayerAct>) {
    if mem::take(&mut self.is_trigger_held) {
      acts.push(GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::Fire {
        is_down: false,
      })));
    }
  }

  /// Sends the sights' release, when they are held.
  fn release_sights(&mut self, acts: &mut Vec<GamePlayerAct>) {
    if mem::take(&mut self.is_sights_held) {
      acts.push(GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::Aim {
        is_down: false,
      })));
    }
  }
}
