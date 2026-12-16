use xrf_game_console::ConsoleFamily;

use crate::console::game_server_line::GameServerLine;

/// Console context family of the server's commands: lines run against `GameServerLine<'a>`, the running loop and what
/// the simulation's commands read, lent for the line.
pub struct GameServerFamily;

impl ConsoleFamily for GameServerFamily {
  type Context<'a> = GameServerLine<'a>;
}
