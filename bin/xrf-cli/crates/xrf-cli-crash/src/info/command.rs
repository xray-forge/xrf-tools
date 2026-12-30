use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_minidump::{
  CrashDump, CrashDumpFrame, CrashDumpModule, CrashDumpReport, CrashDumpThread, SymbolDirectories, SymbolsState,
};
use xrf_output::OutputOptions;

#[derive(Default)]
pub(crate) struct InfoCommand;

impl GenericCommand for InfoCommand {
  fn operation(&self) -> &'static str {
    "info"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to a crash report's directory, or to a minidump")
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about("Print the calls that led to a crash, by the minidump of its report")
      .arg(
        Arg::new("symbols")
          .help("Directory of the crashed build's extracted symbols archive; repeat for more")
          .long("symbols")
          .value_name("DIRECTORY")
          .action(ArgAction::Append)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("threads")
          .help("Print every thread, not the crashed one alone")
          .long("threads")
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);
    let output: OutputOptions = context.get_output().clone();
    let symbols: Vec<PathBuf> = matches
      .get_many::<PathBuf>("symbols")
      .map(|symbols| symbols.cloned().collect())
      .unwrap_or_default();

    if let Some(missing) = symbols.iter().find(|directory| !directory.is_dir()) {
      return Err(XrfError::not_found(format!("the symbols directory {} does not exist", format_path(missing))).into());
    }

    let dump: PathBuf = Self::find_dump(path)?;
    let report: CrashDumpReport = CrashDump::read(&dump)?.decode(&SymbolDirectories::new(symbols))?;

    xrf_output::heading!(output, "Crash: {}", format_path(&dump));
    xrf_output::info!(output, "System: {}", report.system);
    xrf_output::info!(
      output,
      "Reason: {}",
      report
        .reason
        .as_deref()
        .unwrap_or("none, so the dump was asked for; the report.txt tells of the panic or the freeze")
    );

    // A dump taken from outside, as Task Manager does, has no crashed thread.
    let is_every_thread: bool = matches.get_flag("threads") || !report.threads.iter().any(|thread| thread.is_crashed);

    for thread in &report.threads {
      if thread.is_crashed || is_every_thread {
        Self::print_thread(&output, thread, report.reason.is_some());
      }
    }

    Self::print_missing(&output, &report);
    context.set_result(|| &report)?;

    Ok(())
  }
}

impl InfoCommand {
  /// Name of the minidump in a crash report's directory.
  const DUMP: &'static str = "crash.dmp";

  /// Returns the minidump that `path` is, or that the report's directory at `path` holds.
  fn find_dump(path: &Path) -> XrfResult<PathBuf> {
    if !path.is_dir() {
      return Ok(path.to_path_buf());
    }

    let dump: PathBuf = path.join(Self::DUMP);

    if dump.is_file() {
      Ok(dump)
    } else {
      Err(XrfError::not_found(format!(
        "{} holds no {}: its report.txt is all there is of the crash",
        format_path(path),
        Self::DUMP
      )))
    }
  }

  /// Prints `thread`, marking the one that the dump is of. It crashed if the dump `is_crash`.
  fn print_thread(output: &OutputOptions, thread: &CrashDumpThread, is_crash: bool) {
    xrf_output::heading!(
      output,
      "Thread {}{}{}",
      thread.id,
      thread
        .name
        .as_deref()
        .map(|name| format!(" '{name}'"))
        .unwrap_or_default(),
      match (thread.is_crashed, is_crash) {
        (true, true) => ", crashed",
        (true, false) => ", the one dumped",
        (false, _) => "",
      }
    );

    for (index, frame) in thread.frames.iter().enumerate() {
      xrf_output::info!(output, "{index:>4}: {}", Self::format_frame(frame));

      if let Some(file) = &frame.file {
        let line: String = frame.line.map(|line| format!(":{line}")).unwrap_or_default();

        xrf_output::info!(output, "        at {file}{line}");
      }
    }

    if thread.is_cut {
      xrf_output::info!(output, "      further callers are left out");
    }
  }

  fn format_frame(frame: &CrashDumpFrame) -> String {
    let call: String = match (&frame.function, &frame.module) {
      (Some(function), _) => function.clone(),
      (None, Some(module)) => format!("{module}+{:#x}", frame.offset),
      (None, None) => format!("{:#x}", frame.offset),
    };

    if frame.is_guessed {
      format!("{call} (a guess)")
    } else {
      call
    }
  }

  /// Warns of the program's missing symbols. A system library's are never looked for elsewhere, and its frames say so
  /// themselves.
  fn print_missing(output: &OutputOptions, report: &CrashDumpReport) {
    let Some(program) = report.modules.iter().find(|module| module.is_program) else {
      return;
    };

    match program.symbols {
      SymbolsState::Found if !program.has_image => xrf_output::warning!(
        output,
        "{} itself was not found, only its symbols, so its callers are guesses and some may be missing. Pass a \
         directory that holds it by that name with --symbols",
        program.name
      ),
      SymbolsState::Found => {}
      SymbolsState::Missing => Self::warn_of_symbols(output, program, "were not found"),
      SymbolsState::Unreadable => Self::warn_of_symbols(output, program, "are damaged"),
      SymbolsState::Mismatched => Self::warn_of_symbols(output, program, "are of another build, and were not used"),
    }
  }

  fn warn_of_symbols(output: &OutputOptions, program: &CrashDumpModule, problem: &str) {
    xrf_output::warning!(
      output,
      "The symbols of {} {problem}. Pass the crashed build's extracted archive with --symbols. Build id: {}",
      program.name,
      program.id.as_deref().unwrap_or("none")
    );
  }
}
