//! Bridge: an MCP server over standard streams that starts the native game as a child and drives it over the child's
//! streams. It is a separate executable, not a game subcommand, so an open agent session never blocks rebuilding the
//! game.

use std::io::{self, BufReader};
use std::process::ExitCode;

use xrf_game_mcp::{GameBridge, McpServer};

fn main() -> ExitCode {
  // Its standard output carries the protocol, so it logs nothing: the game's log file holds every record.
  let mut server: McpServer = McpServer::new(GameBridge::locate());

  match server.serve(BufReader::new(io::stdin().lock()), io::stdout().lock()) {
    Ok(()) => ExitCode::SUCCESS,
    Err(_) => ExitCode::FAILURE,
  }
}
