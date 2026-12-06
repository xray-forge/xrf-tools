use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_weapons::{WeaponCommand, WeaponHand, WeaponMotionPlay};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::hud::game_hud::GameHud;
use crate::state::game_command::GameCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_weapon_frame::GameWeaponFrame;

/// Console command for the player's drawn firearm: it shows the weapon as the latest frame holds it, or works it as
/// its keys do. Actions go through the loop, so they are recorded, replayed and refused during replays.
pub(crate) struct GameWeaponCommands;

impl GameWeaponCommands {
  pub(crate) const WEAPON: &'static str = "weapon";

  /// Actions by name, with what each sends and says once taken.
  const ACTIONS: [(&'static str, WeaponCommand, &'static str); 8] = [
    ("fire", WeaponCommand::Fire { is_down: true }, "The trigger is pulled"),
    (
      "release",
      WeaponCommand::Fire { is_down: false },
      "The trigger is let go",
    ),
    ("aim", WeaponCommand::Aim { is_down: true }, "The sights are raised"),
    ("lower", WeaponCommand::Aim { is_down: false }, "The sights are lowered"),
    ("reload", WeaponCommand::Reload, "The weapon reloads"),
    (
      "ammo",
      WeaponCommand::NextAmmoType,
      "The weapon reloads with the next ammo type",
    ),
    (
      "mode_next",
      WeaponCommand::FireMode { is_next: true },
      "The fire mode turns forward",
    ),
    (
      "mode_prev",
      WeaponCommand::FireMode { is_next: false },
      "The fire mode turns back",
    ),
  ];

  /// Registers the weapon command.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::WEAPON,
      "[fire|release|aim|lower|reload|ammo|mode_next|mode_prev]",
      "shows the player's drawn firearm: its state and motion, rounds loaded and carried, ammo and fire mode; or works \
       it as its keys do, the trigger and the sights held until released and lowered",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| match argument.map(str::trim) {
        None | Some("") => ConsoleReply::Now(state.with_latest(Self::describe)),
        Some(name) => Self::run(state, name),
      },
    ));
  }

  /// Sends the action `name` to the loop, or says it is none.
  fn run(state: &GameConsoleState<'_>, name: &str) -> ConsoleReply {
    match Self::ACTIONS.iter().find(|(action, ..)| *action == name) {
      Some((_, command, done)) => state.send(GameCommand::Weapon(*command), done),
      None => ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{name}' is no weapon action: {}",
        Self::ACTIONS.map(|(action, ..)| action).join(", ")
      ))),
    }
  }

  /// Describes the drawn firearm of `frame`, or says none is drawn.
  fn describe(frame: &GameFrame) -> ConsoleAnswer {
    let Some(weapon) = frame.weapon.as_ref() else {
      return ConsoleAnswer::fail("The player has no firearm drawn: take one with 'activate <slot>'");
    };

    ConsoleAnswer::succeed(Self::create_lines(weapon))
  }

  /// Lines of `weapon`: what it is and does, its motion, its rounds as the HUD reads them, then any recoil playing.
  pub(crate) fn create_lines(weapon: &GameWeaponFrame) -> Vec<String> {
    let hand: &WeaponHand = &weapon.hand;
    let motion: String = hand.motion.as_ref().map_or_else(
      || String::from("no motion"),
      |motion: &WeaponMotionPlay| match motion.end {
        Some(end) => format!(
          "motion {} {} of {} ms",
          motion.alias,
          weapon.now.saturating_sub(motion.started) / 1_000,
          end.saturating_sub(motion.started) / 1_000
        ),
        None => format!("motion {} looping", motion.alias),
      },
    );

    let mut lines: Vec<String> = [
      format!(
        "{} (item {}) {}{}",
        hand.section,
        hand.item.get_raw(),
        hand.state.get_name(),
        if hand.is_zoomed { ", aimed" } else { "" }
      ),
      motion,
      format!(
        "rounds {}/{}, carried {}{}",
        weapon.rounds,
        weapon.magazine_size,
        weapon.carried,
        weapon.fire_mode.map_or_else(String::new, |mode| format!(
          ", fire mode {}",
          GameHud::format_fire_mode(mode)
        ))
      ),
      format!("ammo {}", weapon.ammo.as_deref().unwrap_or("none")),
      format!("dispersion {:.2} degrees", weapon.dispersion.to_degrees()),
    ]
    .into();

    if weapon.recoil != (0.0, 0.0) {
      lines.push(format!(
        "recoil {:.2} degrees up, {:.2} aside",
        weapon.recoil.0.to_degrees(),
        weapon.recoil.1.to_degrees()
      ));
    }

    lines
  }
}
