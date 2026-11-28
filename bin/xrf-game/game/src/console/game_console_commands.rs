use xrf_game_console::{ConsoleAnswer, ConsoleCommand};
use xrf_game_movement::MovementCommand;

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::read::game_alife_read::GameAlifeRead;
use crate::console::read::game_status_read::GameStatusRead;
use crate::state::game_command::GameCommand;

/// The game's own console commands. A command that changes a system sends that system's command through the game loop,
/// so the change is recorded and replayed, and answers whether the loop takes it; one that shows a system's state asks
/// the loop for a read and answers once it comes. A system's command is added here beside the rest; a script's,
/// registered later in the console's registry, joins or overrides them.
pub(crate) struct GameConsoleCommands;

impl GameConsoleCommands {
  /// Every command the game starts its console with.
  pub(crate) fn create() -> Vec<ConsoleCommand<GameConsoleFamily>> {
    vec![
      ConsoleCommand::new("quit", "", "quits the game", |state: &mut GameConsoleState<'_>, _| {
        state.effects.push(GameConsoleEffect::Quit);

        ConsoleAnswer::succeed(vec![String::from("Quitting")])
      }),
      ConsoleCommand::new(
        "save",
        "",
        "saves the settings changed here to the settings file",
        |state: &mut GameConsoleState<'_>, _| state.save(),
      ),
      ConsoleCommand::new(
        "bind",
        "<action> <key>",
        "binds an action to a key in place of the tree's (forward, back, lstrafe, rstrafe, jump, crouch, accel, \
         sprint_toggle, noclip; a key by SDL's name or X-Ray's), none to restore the tree's",
        |state: &mut GameConsoleState<'_>, argument| state.bind(GameConsoleState::BINDINGS, argument),
      ),
      ConsoleCommand::new(
        "bind_sec",
        "<action> <key>",
        "binds an action's second key, as bind does its main one",
        |state: &mut GameConsoleState<'_>, argument| state.bind(GameConsoleState::BINDINGS_SECONDARY, argument),
      ),
      ConsoleCommand::new(
        "sensitivity",
        "<radians a count>",
        "shows or sets how far a count of the mouse turns the look, in X-Ray's mouse_sens place",
        |state: &mut GameConsoleState<'_>, argument| state.set_or_show(GameConsoleState::SENSITIVITY, argument),
      ),
      ConsoleCommand::new(
        "noclip",
        "",
        "switches between walking and flying through everything",
        |state: &mut GameConsoleState<'_>, _| {
          state.send(GameCommand::Movement(MovementCommand::ToggleMode), "Movement switched")
        },
      ),
      ConsoleCommand::new(
        "status",
        "",
        "where the game stands: its tick and day, the camera, the objects",
        |state: &mut GameConsoleState<'_>, _| state.ask(GameStatusRead),
      ),
      ConsoleCommand::new(
        "alife_status",
        "",
        "where A-Life stands: its objects online and in squads, its distances, its last update",
        |state: &mut GameConsoleState<'_>, _| state.ask(GameAlifeRead),
      ),
    ]
  }
}
