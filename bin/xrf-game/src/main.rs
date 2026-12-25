#![doc = include_str!("../README.md")]

use std::panic::{self, AssertUnwindSafe};
use std::process::ExitCode;
use std::sync::Arc;
use std::{io, thread};

use xrf_cpu_check::CpuCheck;
use xrf_error::{XrfError, XrfResult};
use xrf_game::{
  GameCrashHandler, GameCrashReports, GameDefinitionDocs, GameDescriber, GameDirectories, GameLaunchPlan,
  GameLaunchRun, GameLog, GameLogSetup, GameRun,
};
use xrf_game_presentation::GameRunEnd;
use xrf_game_wire::GameLaunch;
use xrf_logging::ProcessStart;

fn main() -> ExitCode {
  CpuCheck::report_to_dialog("XRF").unwrap_or_else(run)
}

/// The program itself, kept out of `main` so nothing built for a newer processor runs before the check.
#[inline(never)]
fn run() -> ExitCode {
  xrf_profiler::start();

  ProcessStart::stamp();

  // A command line the game does not take, or whose options cannot go together, is refused before anything of a run
  // starts, with its own exit code; `--help` and `--version` print and succeed.
  let plan: GameLaunchPlan = match GameLaunchPlan::parse() {
    Ok(plan) => plan,
    Err(refused) => {
      // Clap writes help and the version on standard output and a refusal on standard error; a stream that cannot be
      // written to leaves the exit code to tell.
      drop(refused.print());

      return if refused.use_stderr() {
        ExitCode::from(GameLaunch::USAGE_EXIT_CODE)
      } else {
        ExitCode::SUCCESS
      };
    }
  };

  // A verb answers in place of a game, before the log, the crash handler or the game's directories start.
  let answered: Option<XrfResult<()>> = match &plan.run {
    GameLaunchRun::Help { is_json } => {
      Some(GameDescriber::write_help(&mut io::stdout().lock(), *is_json).map_err(XrfError::from))
    }
    GameLaunchRun::ExportDefinitionDocs { directory } => {
      Some(GameDefinitionDocs::write(directory, &mut io::stdout().lock()))
    }
    _ => None,
  };

  if let Some(answered) = answered {
    return match answered {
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
    is_attended: plan.run.is_attended(),
    version: env!("CARGO_PKG_VERSION"),
    log_file: log.file.clone(),
    settings_file: directories.get_settings_files().into_iter().find(|file| file.is_file()),
    reports: directories.get_crashes_directory().map(GameCrashReports::new),
  }
  .install();

  // The run stops its window before a panic leaves it; the panic is told and goes on, so the process ends with 101. A
  // build that aborts on panic never gets here: its hook told the panic.
  let ran: thread::Result<XrfResult<GameRunEnd>> =
    panic::catch_unwind(AssertUnwindSafe(|| GameRun::run(&plan, &directories, log)));

  match ran {
    Ok(Ok(end)) => {
      log::info!(
        "Exiting with code {} after {:.1?}: {}",
        GameRun::get_exit_code(&end),
        ProcessStart::get_uptime(),
        end.describe()
      );

      ExitCode::from(GameRun::get_exit_code(&end))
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
