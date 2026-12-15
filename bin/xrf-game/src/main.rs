#![doc = include_str!("../README.md")]

use std::panic::{self, AssertUnwindSafe};
use std::process::ExitCode;
use std::sync::Arc;
use std::{io, thread};

use clap::Parser;
use xrf_error::XrfResult;
use xrf_game::{
  GameArguments, GameCrashHandler, GameCrashReports, GameDescriber, GameDirectories, GameLog, GameLogSetup, GameRun,
  GameRunEnd, GameVerbArgument,
};
use xrf_game_settings::GameSettings;
use xrf_logging::ProcessStart;

fn main() -> ExitCode {
  xrf_profiler::start();

  ProcessStart::stamp();

  let arguments: GameArguments = GameArguments::parse();

  // A verb answers in place of a game, before the log, the crash handler or the game's directories start.
  if let Some(GameVerbArgument::Help { json }) = arguments.verb {
    return match GameDescriber::write_help(&mut io::stdout().lock(), json) {
      Ok(()) => ExitCode::SUCCESS,
      #[expect(
        clippy::print_stderr,
        reason = "a verb answers on the standard streams, with no log to tell"
      )]
      Err(error) => {
        eprintln!("xrf-game: {error}");

        ExitCode::FAILURE
      }
    };
  }

  let directories: GameDirectories = GameDirectories::for_game();

  let log: GameLog = GameLogSetup::install(&directories, env!("CARGO_PKG_VERSION"));
  let crash: Arc<GameCrashHandler> = GameCrashHandler {
    is_attended: arguments.is_attended(),
    version: env!("CARGO_PKG_VERSION"),
    log_file: log.file.clone(),
    settings_file: directories.get_settings_files().into_iter().find(|file| file.is_file()),
    reports: directories.get_crashes_directory().map(GameCrashReports::new),
  }
  .install();

  // The run stops its window before a panic leaves it; the panic is told and goes on, so the process ends with 101. A
  // build that aborts on panic never gets here: its hook told the panic. A headless run reads no settings and opens no
  // window.
  let ran: thread::Result<XrfResult<GameRunEnd>> = if arguments.headless {
    panic::catch_unwind(AssertUnwindSafe(|| GameRun::run_headless(&arguments)))
  } else {
    let settings: GameSettings =
      GameSettings::load(&directories.get_settings_files(), arguments.preset, &arguments.sets);

    log::info!(
      "Settings resolved: window {:?} {}x{}, antialiasing {:?}, shadows {} at {}",
      settings.window.mode,
      settings.window.width,
      settings.window.height,
      settings.view.antialiasing,
      if settings.view.shadows.is_enabled { "on" } else { "off" },
      settings.view.shadows.resolution
    );

    panic::catch_unwind(AssertUnwindSafe(|| {
      GameRun::run(&arguments, &settings, &directories, log)
    }))
  };

  match ran {
    Ok(Ok(end)) => {
      log::info!(
        "Exiting with code {} after {:.1?}: {}",
        end.get_exit_code(),
        ProcessStart::get_uptime(),
        end.describe()
      );

      ExitCode::from(end.get_exit_code())
    }
    #[expect(
      clippy::print_stderr,
      reason = "a run started from a terminal says why it cannot start where it was started, not only in its log"
    )]
    Ok(Err(error)) => {
      log::error!("The game cannot run: {error}");
      eprintln!("xrf-game: {error}");
      crash.handle(Some(error.to_string()));

      ExitCode::FAILURE
    }
    Err(payload) => {
      crash.handle(None);

      panic::resume_unwind(payload)
    }
  }
}
