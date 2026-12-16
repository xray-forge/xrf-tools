use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_contract::WeaponCommand;
use xrf_game_server::GameServerLine;
use xrf_game_state::{GameCommand, GameControl, GameControlCommand};

use crate::console::commands::weapon::game_attack_command::GameAttackCommand;
use crate::console::commands::weapon::game_weapon_aim_command::GameWeaponAimCommand;
use crate::console::commands::weapon::game_weapon_ammo_command::GameWeaponAmmoCommand;
use crate::console::commands::weapon::game_weapon_command::GameWeaponCommand;
use crate::console::commands::weapon::game_weapon_fire_command::GameWeaponFireCommand;
use crate::console::commands::weapon::game_weapon_lower_command::GameWeaponLowerCommand;
use crate::console::commands::weapon::game_weapon_mode_next_command::GameWeaponModeNextCommand;
use crate::console::commands::weapon::game_weapon_mode_prev_command::GameWeaponModePrevCommand;
use crate::console::commands::weapon::game_weapon_release_command::GameWeaponReleaseCommand;
use crate::console::commands::weapon::game_weapon_reload_command::GameWeaponReloadCommand;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Console commands for firearms: the player's drawn one, shown as it stands between two ticks or worked as its keys
/// do, and a creature's attack. Acts go through the loop, so they are recorded, replayed and refused during replays.
pub(crate) struct GameWeaponCommands;

impl GameWeaponCommands {
  /// The weapon group's name: `weapon` shows the drawn firearm, its verbs work it.
  pub(crate) const WEAPON: &'static str = "weapon";

  /// Registers weapon commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameWeaponCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponFireCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponReleaseCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponAimCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponLowerCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponReloadCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponAmmoCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponModeNextCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponModePrevCommand>());
    registry.register(ConsoleCommand::of::<GameAttackCommand>());
  }

  /// Sends the player's weapon `command` to the loop, answering `done` once a tick takes it.
  pub(crate) fn send(state: &GameConsoleState<'_>, command: WeaponCommand, done: &str) -> ConsoleReply {
    let Some(player) = state.server.find_player() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_PLAYER));
    };

    state.server.send(
      GameCommand::Control(GameControlCommand {
        creature: player,
        control: GameControl::Weapon(command),
      }),
      done,
    )
  }
}
