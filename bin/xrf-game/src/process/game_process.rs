use std::io::{self, Write};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

use xrf_build_info::build_info;
use xrf_env_flags::{EnvFlag, EnvFlagReading};
use xrf_error::XrfResult;
use xrf_game_presentation::{GameRunContext, GameRunInfo, GameRunPaths};
use xrf_game_wire::GameLaunch;
use xrf_logging::ProcessStart;
use xrf_machine_info::MachineInfo;
use xrf_renderer::EmbeddedShaders;

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_crash_handler::GameCrashHandler;
use crate::crash::game_crash_monitor::GameCrashMonitor;
use crate::crash::game_crash_watch::GameCrashWatch;
use crate::description::game_definition_schema_files::GameDefinitionSchemaFiles;
use crate::description::game_describer::GameDescriber;
use crate::description::game_environment_describer::GameEnvironmentDescriber;
use crate::directories::game_directories::GameDirectories;
use crate::launch::game_launch_answer::GameLaunchAnswer;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::logging::game_log::GameLog;
use crate::logging::game_log_setup::GameLogSetup;
use crate::run::game_exit::GameExit;
use crate::run::game_run::GameRun;

/// Game process, which reads its command line and turns the outcome into an exit code.
pub struct GameProcess;

impl GameProcess {
  /// Reads the command line, then refuses it, answers it from the build, or runs it on a game tree. Call it once. The
  /// crash monitor's process does its own work here instead.
  ///
  /// It is never inlined, so nothing built for a newer processor runs in `main` before the processor check.
  #[inline(never)]
  pub fn run() -> ExitCode {
    if let Some(exit) = GameCrashMonitor::run() {
      return exit;
    }

    xrf_profiler::start();

    ProcessStart::stamp();

    match GameLaunchPlan::parse() {
      Ok(GameLaunchPlan::Answer(answer)) => Self::answer(&answer),
      Ok(GameLaunchPlan::Run(run)) => Self::play(&run),
      Err(refused) => Self::refuse(&refused),
    }
  }

  /// Prints clap's message and returns the exit code: success for `--help` and `--version`, and
  /// [`GameLaunch::USAGE_EXIT_CODE`] for a refused command line.
  fn refuse(refused: &clap::Error) -> ExitCode {
    // Clap prints help and the version on standard output, and a refusal on standard error. A stream that cannot be
    // written leaves only the exit code.
    drop(refused.print());

    if refused.use_stderr() {
      ExitCode::from(GameLaunch::USAGE_EXIT_CODE)
    } else {
      ExitCode::SUCCESS
    }
  }

  /// Writes `answer` on standard output, or the reason it failed on standard error.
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

  /// Writes `answer` to `output`. An answer made of files writes them to its directory and reports them on `output`.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found to export shaders under, or when a file or `output` cannot be written.
  pub(crate) fn write_answer(answer: &GameLaunchAnswer, output: &mut impl Write) -> XrfResult<()> {
    match answer {
      GameLaunchAnswer::Help { is_json } => GameDescriber::write_help(output, *is_json)?,
      GameLaunchAnswer::ExportShaders { directory, tree } => {
        let directory: PathBuf = tree.read_shader_directory(directory.as_deref())?;
        let count: usize = EmbeddedShaders::export(&directory)?;

        writeln!(output, "Wrote {count} shaders to {}", directory.display())?;
      }
      GameLaunchAnswer::ExportSchemas { directory } => {
        let count: usize = GameDefinitionSchemaFiles::export(directory)?;

        writeln!(output, "Wrote {count} schema files to {}", directory.display())?;
      }
    }

    Ok(())
  }

  /// Runs `run` under the log and the crash handler, and returns its exit code, or a failure when it cannot run. A
  /// panic is reported and resumed, so the process ends with code 101.
  fn play(run: &GameLaunchRun) -> ExitCode {
    let directories: GameDirectories = GameDirectories::for_game();
    let log: GameLog = GameLogSetup::install(&directories, env!("CARGO_PKG_VERSION"));
    let context: Arc<GameRunContext> = Arc::new(GameRunContext::new(Self::read_run_info(
      run,
      &directories,
      log.file.as_deref(),
    )));
    let crash: Arc<GameCrashHandler> = GameCrashHandler {
      is_attended: run.is_attended(),
      run: Arc::clone(&context),
      watch: run
        .is_game()
        .then(|| GameCrashWatch::start(&context, run.is_attended())),
    }
    .install();

    // The run closes its window before a panic reaches this. A build that aborts on panic never gets here: its hook
    // reported the panic.
    let ran: thread::Result<XrfResult<GameExit>> =
      panic::catch_unwind(AssertUnwindSafe(|| GameRun::run(run, &directories, log, context)));

    match ran {
      Ok(Ok(exit)) => {
        log::info!(
          "Exiting with code {} after {:.1?}: {}",
          exit.code,
          ProcessStart::get_uptime(),
          exit.reason
        );
        crash.finish();

        ExitCode::from(exit.code)
      }
      #[expect(
        clippy::print_stderr,
        reason = "a run started from a terminal says why it cannot start where it was started, not only in its log"
      )]
      Ok(Err(error)) => {
        log::error!("The game cannot run: {error}");
        eprintln!("xrf-game: {error}");

        // A panic of the game's loop ends a run as an error too.
        if run.is_error_reported() || crash.has_panicked() {
          crash.stop(GameCrashCause::Error(error.to_string()));
        } else {
          crash.finish();
        }

        ExitCode::FAILURE
      }
      Err(payload) => {
        crash.stop(GameCrashCause::Panic);

        panic::resume_unwind(payload)
      }
    }
  }

  /// Reads the facts of `run`, which keeps its files in `directories` and logs to `log`.
  fn read_run_info(run: &GameLaunchRun, directories: &GameDirectories, log: Option<&Path>) -> GameRunInfo {
    let settings: Vec<PathBuf> = directories.get_settings_files();

    GameRunInfo {
      build: build_info!(),
      machine: MachineInfo::read(),
      process: std::process::id(),
      // `args` would panic on an argument that is not UTF-8.
      command_line: std::env::args_os()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect(),
      is_development: run.is_development(),
      paths: GameRunPaths {
        tree: run.get_tree().read_root().ok(),
        log: log.map(Path::to_path_buf),
        settings: settings
          .iter()
          .find(|file| file.is_file())
          .or_else(|| settings.first())
          .cloned(),
        saves: directories.get_saves_directory(),
        screenshots: directories.get_screenshots_directory(),
        crashes: directories.get_crashes_directory(),
        cache: directories.get_cache_root(),
      },
      environment: GameEnvironmentDescriber::list()
        .into_iter()
        .copied()
        .map(EnvFlag::to_reading)
        .filter(EnvFlagReading::is_set)
        .collect(),
    }
  }
}
