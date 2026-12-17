//! Bridge: an MCP server over standard streams that starts the native game as a child and drives it over the child's
//! streams. It is a separate executable, not a game subcommand, so an open agent session never blocks rebuilding the
//! game.

use std::io::{self, BufReader};
use std::process::ExitCode;

use xrf_cpu_check::CpuCheck;
use xrf_game_mcp::{GameBridge, GameBridgeLogSetup, McpServer};

fn main() -> ExitCode {
  CpuCheck::report_to_console("xrf-game-mcp").unwrap_or_else(run)
}

/// The program itself, kept out of `main` so nothing built for a newer processor runs before the check.
#[inline(never)]
fn run() -> ExitCode {
  // Its standard output carries the protocol alone, so it logs to standard error and its own log file.
  GameBridgeLogSetup::install();

  let mut server: McpServer = McpServer::new(GameBridge::locate());

  match server.serve(BufReader::new(io::stdin().lock()), io::stdout().lock()) {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      log::error!("The bridge stops, as its client's streams failed: {error}");

      ExitCode::FAILURE
    }
  }
}
