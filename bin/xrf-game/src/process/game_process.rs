use std::io::{self, Write};
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

use xrf_error::XrfResult;
use xrf_game_wire::GameLaunch;
use xrf_logging::ProcessStart;
use xrf_renderer::EmbeddedShaders;

use crate::crash::game_crash_handler::GameCrashHandler;
use crate::crash::game_crash_reports::GameCrashReports;
use crate::description::game_definition_docs::GameDefinitionDocs;
use crate::description::game_describer::GameDescriber;
use crate::directories::game_directories::GameDirectories;
use crate::launch::game_launch_answer::GameLaunchAnswer;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::logging::game_log::GameLog;
use crate::logging::game_log_setup::GameLogSetup;
use crate::run::game_exit::GameExit;
use crate::run::game_run::GameRun;

/// The game's process: the one place its command line is read and an outcome becomes an exit code.
pub struct GameProcess;

impl GameProcess {
  /// Reads the process's command line and does what it asks: refuses it, answers it from the build, or runs it on a
  /// game tree. Call it once. Never inlined, so nothing built for a newer processor runs in `main` before its check.
  #[inline(never)]
  pub fn run() -> ExitCode {
    xrf_profiler::start();

    ProcessStart::stamp();

    match GameLaunchPlan::parse() {
      Ok(GameLaunchPlan::Answer(answer)) => Self::answer(&answer),
      Ok(GameLaunchPlan::Run(run)) => Self::play(&run),
      Err(refused) => Self::refuse(&refused),
    }
  }

  /// Prints clap's error for a command line that asks for nothing to do: `--help` and `--version`, which succeed, and
  /// one the game does not take, with its own exit code.
  fn refuse(refused: &clap::Error) -> ExitCode {
    // Clap writes help and the version on standard output and a refusal on standard error; a stream that cannot be
    // written to leaves the exit code to tell.
    drop(refused.print());

    if refused.use_stderr() {
      ExitCode::from(GameLaunch::USAGE_EXIT_CODE)
    } else {
      ExitCode::SUCCESS
    }
  }

  /// Writes `answer` on standard output, or why it could not be written on standard error.
  fn answer(answer: &GameLaunchAnswer) -> ExitCode {
    match Self::write_answer(answer, &mut io::stdout().lock()) {
      Ok(()) => ExitCode::SUCCESS,
      #[expect(
        clippy::print_stderr,
        reason = "an answer is written on the standard streams, with no log to tell"
      )]
      Err(error) => {
        eprintln!("xrf-game: {error}");

        ExitCode::FAILURE
      }
    }
  }

  /// Writes `answer` to `output`, its files where it says, saying there how many it wrote.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found to export shaders under, or for a file or an `output` that cannot be
  /// written.
  pub(crate) fn write_answer(answer: &GameLaunchAnswer, output: &mut impl Write) -> XrfResult<()> {
    match answer {
      GameLaunchAnswer::Help { is_json } => GameDescriber::write_help(output, *is_json)?,
      GameLaunchAnswer::ExportShaders { directory, tree } => {
        let directory: PathBuf = tree.read_shader_directory(directory.as_deref())?;
        let count: usize = EmbeddedShaders::export(&directory)?;

        writeln!(output, "Wrote {count} shaders to {}", directory.display())?;
      }
      GameLaunchAnswer::ExportDefinitionDocs { directory } => GameDefinitionDocs::write(directory, output)?,
    }

    Ok(())
  }

  /// Runs `run` under the log and the crash handler, returning its exit code, or a failure's for a run that cannot run.
  /// A panic is told and goes on, so the process ends with 101.
  fn play(run: &GameLaunchRun) -> ExitCode {
    let directories: GameDirectories = GameDirectories::for_game();
    let log: GameLog = GameLogSetup::install(&directories, env!("CARGO_PKG_VERSION"));
    let crash: Arc<GameCrashHandler> = GameCrashHandler {
      is_attended: run.is_attended(),
      version: env!("CARGO_PKG_VERSION"),
      log_file: log.file.clone(),
      settings_file: directories.get_settings_files().into_iter().find(|file| file.is_file()),
      reports: directories.get_crashes_directory().map(GameCrashReports::new),
    }
    .install();

    // The run stops its window before a panic leaves it. A build that aborts on panic never gets here: its hook told
    // the panic.
    let ran: thread::Result<XrfResult<GameExit>> =
      panic::catch_unwind(AssertUnwindSafe(|| GameRun::run(run, &directories, log)));

    match ran {
      Ok(Ok(exit)) => {
        log::info!(
          "Exiting with code {} after {:.1?}: {}",
          exit.code,
          ProcessStart::get_uptime(),
          exit.reason
        );

        ExitCode::from(exit.code)
      }
      #[expect(
        clippy::print_stderr,
        reason = "a run started from a terminal says why it cannot start where it was started, not only in its log"
      )]
      Ok(Err(error)) => {
        log::error!("The game cannot run: {error}");
        eprintln!("xrf-game: {error}");

        if run.is_game() {
          crash.handle(Some(error.to_string()));
        }

        ExitCode::FAILURE
      }
      Err(payload) => {
        crash.handle(None);

        panic::resume_unwind(payload)
      }
    }
  }
}
