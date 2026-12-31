use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_contract::WeaponCommand;
use xrf_game_state::{GameCommandKind, GameControl, GameControlCommand};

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
use crate::console::commands::weapon::game_weapon_switch_command::GameWeaponSwitchCommand;
use crate::console::commands::weapon::game_weapon_zoom_in_command::GameWeaponZoomInCommand;
use crate::console::commands::weapon::game_weapon_zoom_out_command::GameWeaponZoomOutCommand;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Console commands for the player's drawn firearm and a creature's attack. Actions go through the loop, so they are
/// recorded, and refused during replays.
pub(crate) struct GameWeaponCommands;

impl GameWeaponCommands {
  /// Name of the weapon command group.
  pub(crate) const WEAPON: &'static str = "weapon";

  /// Registers weapon commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameWeaponCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponFireCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponReleaseCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponAimCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponLowerCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponZoomInCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponZoomOutCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponReloadCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponAmmoCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponSwitchCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponModeNextCommand>());
    registry.register(ConsoleCommand::of::<GameWeaponModePrevCommand>());
    registry.register(ConsoleCommand::of::<GameAttackCommand>());
  }

  /// Sends the player's weapon `command` to the loop, and answers `done` once a tick takes it.
  pub(crate) fn send(line: &mut GameServerLine<'_>, command: WeaponCommand, done: &str) -> ConsoleReply {
    let Some(player) = line.find_player() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_PLAYER));
    };

    line.send(
      GameCommandKind::Control(GameControlCommand {
        creature: player,
        control: GameControl::Weapon(command),
      }),
      done,
    )
  }
}
