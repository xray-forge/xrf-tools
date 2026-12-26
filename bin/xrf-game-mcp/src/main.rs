//! MCP server over standard streams that starts or attaches to the native game and drives it.
//!
//! It is a separate executable rather than a game subcommand, so an open agent session never blocks rebuilding the
//! game.

use std::io::{self, BufReader};
use std::process::ExitCode;

use xrf_cpu_check::CpuCheck;
use xrf_game_mcp::{GameBridge, GameBridgeLogSetup, McpServer};

fn main() -> ExitCode {
  CpuCheck::report_to_console("xrf-game-mcp").unwrap_or_else(run)
}

/// Runs the program, apart from `main` so no code built for a newer processor runs before the check.
#[inline(never)]
fn run() -> ExitCode {
  // Standard output carries only the protocol, so logging goes to standard error and a log file.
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
