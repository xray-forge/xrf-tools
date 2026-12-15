use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_contract::WeaponCommand;
use xrf_game_state::{GameCommand, GameControl, GameControlCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::weapon::game_weapon_read::GameWeaponRead;

/// Console command for the player's drawn firearm: it shows the weapon as it stands between two ticks, or works it as
/// its keys do. Actions go through the loop, so they are recorded, replayed and refused during replays.
pub(crate) struct GameWeaponCommands;

impl GameWeaponCommands {
  pub(crate) const WEAPON: &'static str = "weapon";

  /// The actions the command takes.
  const ACTIONS: [GameWeaponAction; 8] = [
    GameWeaponAction {
      name: "fire",
      command: WeaponCommand::Fire { is_down: true },
      done: "The trigger is pulled",
    },
    GameWeaponAction {
      name: "release",
      command: WeaponCommand::Fire { is_down: false },
      done: "The trigger is let go",
    },
    GameWeaponAction {
      name: "aim",
      command: WeaponCommand::Aim { is_down: true },
      done: "The sights are raised",
    },
    GameWeaponAction {
      name: "lower",
      command: WeaponCommand::Aim { is_down: false },
      done: "The sights are lowered",
    },
    GameWeaponAction {
      name: "reload",
      command: WeaponCommand::Reload,
      done: "The weapon reloads",
    },
    GameWeaponAction {
      name: "ammo",
      command: WeaponCommand::NextAmmoType,
      done: "The weapon reloads with the next ammo type",
    },
    GameWeaponAction {
      name: "mode_next",
      command: WeaponCommand::FireMode { is_next: true },
      done: "The fire mode turns forward",
    },
    GameWeaponAction {
      name: "mode_prev",
      command: WeaponCommand::FireMode { is_next: false },
      done: "The fire mode turns back",
    },
  ];

  /// Registers the weapon command.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::WEAPON,
      "[fire|release|aim|lower|reload|ammo|mode_next|mode_prev]",
      "shows the player's drawn firearm: its state and motion, rounds loaded and carried, ammo and fire mode; or works \
       it as its keys do, the trigger and the sights held until released and lowered",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| match argument.map(str::trim) {
        None | Some("") => state.ask(GameWeaponRead),
        Some(name) => Self::run(state, name),
      },
    ));
  }

  /// Sends the action `name` to the loop, or says it is none.
  fn run(state: &GameConsoleState<'_>, name: &str) -> ConsoleReply {
    match Self::ACTIONS.iter().find(|action| action.name == name) {
      Some(action) => match state.find_player() {
        Some(player) => state.send(
          GameCommand::Control(GameControlCommand {
            creature: player,
            control: GameControl::Weapon(action.command),
          }),
          action.done,
        ),
        None => ConsoleReply::Now(ConsoleAnswer::fail("No game runs, so there is no player to act for")),
      },
      None => ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{name}' is no weapon action: {}",
        Self::ACTIONS.map(|action| action.name).join(", ")
      ))),
    }
  }
}

/// One action of the weapon command.
struct GameWeaponAction {
  name: &'static str,
  command: WeaponCommand,
  /// What the console says once it is taken.
  done: &'static str,
}
