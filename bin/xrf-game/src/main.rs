#![doc = include_str!("../README.md")]

use std::process::ExitCode;

use clap::Parser;
use xrf_game::{GameArguments, GameDirectories, GameLog, GameLogSetup, GameRun};
use xrf_game_settings::GameSettings;
use xrf_logging::ProcessStart;

fn main() -> ExitCode {
  xrf_profiler::start();

  ProcessStart::stamp();

  let arguments: GameArguments = GameArguments::parse();
  let directories: GameDirectories = GameDirectories::for_game();

  let log: GameLog = GameLogSetup::install(&directories, env!("CARGO_PKG_VERSION"));

  let settings: GameSettings = GameSettings::load(&directories.get_settings_files(), arguments.preset, &arguments.sets);

  log::info!(
    "Settings resolved: window {:?} {}x{}, antialiasing {:?}, shadows {} at {}",
    settings.window.mode,
    settings.window.width,
    settings.window.height,
    settings.view.antialiasing,
    if settings.view.shadows.is_enabled { "on" } else { "off" },
    settings.view.shadows.resolution
  );

  match GameRun::run(&arguments, &settings, &directories, log) {
    Ok(end) => {
      log::info!(
        "Exiting with code {} after {:.1?}",
        end.get_exit_code(),
        ProcessStart::get_uptime()
      );

      ExitCode::from(end.get_exit_code())
    }
    #[expect(
      clippy::print_stderr,
      reason = "a run started from a terminal says why it cannot start where it was started, not only in its log"
    )]
    Err(error) => {
      log::error!("The game cannot run: {error}");
      eprintln!("xrf-game: {error}");

      ExitCode::FAILURE
    }
  }
}
