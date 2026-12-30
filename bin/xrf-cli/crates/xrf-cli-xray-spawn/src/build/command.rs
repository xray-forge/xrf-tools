use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_spawn_builder::{GameSpawnGamedata, GameSpawnOptions, GameSpawnOutcome, GameSpawnRequest};
use xrf_cli_core::arguments::{InputArgument, JobsArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_output::OutputOptions;

/// Builds a game spawn from a gamedata root's levels, as SDK 0.7's `xrAI -s` does.
#[derive(Default)]
pub(crate) struct BuildCommand;

impl GenericCommand for BuildCommand {
  fn operation(&self) -> &'static str {
    "build"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path(
      "Gamedata root with configs/game_levels.ltx. By default it also holds the levels, under levels/, and the \
        written spawn, under spawns/",
    )
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Build a game spawn from the levels of a gamedata root, as xrAI -s of SDK 0.7 does. It joins each level's \
          level.ai, level.spawn and level.game into one spawn with the game graph, its cross tables, the entities, \
          artefact points and patrols. The same levels always give the same file",
      )
      .arg(
        Arg::new("levels-root")
          .help("Directory of the levels' directories. levels/ under the gamedata root by default")
          .long("levels-root")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dest")
          .help("Path of the .spawn file to write. The game's own spawns/all.spawn under the gamedata root by default")
          .short('d')
          .long("dest")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("levels")
          .help(
            "Levels to build, by directory name, comma-separated or repeated. By default, every level the game lists \
              whose directory has level.ai, level.spawn and level.game",
          )
          .long("levels")
          .action(ArgAction::Append)
          .value_delimiter(',')
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("start")
          .help("Level the actor starts on, if not their own. The actor moves to that level's first game vertex")
          .long("start")
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("strict-separators")
          .help(
            "Refuse the build if a restrictor flagged for the separator check cuts an AI map apart, instead of only \
              reporting it",
          )
          .long("strict-separators")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing spawn, matching its name in any case")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    LtxDialectArgument::declare(JobsArgument::declare(command))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let (destination, name) = Self::split_destination(matches.get_one::<PathBuf>("dest"))?;
    let request: GameSpawnRequest = GameSpawnRequest {
      gamedata: InputArgument::of(matches).clone(),
      levels_root: matches.get_one::<PathBuf>("levels-root").cloned(),
      levels: matches
        .get_many::<String>("levels")
        .map(|levels| levels.cloned().collect()),
      destination,
      name,
      options: GameSpawnOptions {
        start: matches.get_one::<String>("start").cloned(),
        is_separator_strict: matches.get_flag("strict-separators"),
      },
      is_forced: matches.get_flag("force"),
    };
    let outcome: GameSpawnOutcome = GameSpawnGamedata::build(
      &request,
      LtxDialectArgument::of(matches).as_ref(),
      &CliJob::for_output(context.get_output()),
    )?;

    Self::print(context.get_output(), &outcome);
    context.set_result(|| &outcome)?;

    Ok(())
  }
}

impl BuildCommand {
  /// Default name of the written spawn, which the game loads.
  const DEFAULT_NAME: &'static str = "all";

  /// Splits `dest` into the directory and the name of its `.spawn` file, or returns the default name without `dest`.
  ///
  /// # Errors
  ///
  /// Returns an error when `dest` does not name a `.spawn` file.
  fn split_destination(dest: Option<&PathBuf>) -> XrfResult<(Option<PathBuf>, String)> {
    let Some(dest) = dest else {
      return Ok((None, String::from(Self::DEFAULT_NAME)));
    };
    let name: Option<&str> = dest
      .extension()
      .filter(|extension| extension.eq_ignore_ascii_case("spawn"))
      .and_then(|_| dest.file_stem())
      .and_then(|stem| stem.to_str())
      .filter(|stem| !stem.is_empty());
    let Some(name) = name else {
      return Err(XrfError::invalid(format!(
        "{} names no .spawn file to write",
        format_path(dest)
      )));
    };
    let directory: PathBuf = dest
      .parent()
      .filter(|parent| !parent.as_os_str().is_empty())
      .map_or_else(|| PathBuf::from("."), Path::to_path_buf);

    Ok((Some(directory), String::from(name)))
  }

  /// Prints the findings of the build, then the written file.
  fn print(output: &OutputOptions, outcome: &GameSpawnOutcome) {
    for check in outcome.report.checks() {
      for finding in check.findings() {
        xrf_output::warning!(
          output,
          "{}: {}",
          finding.subject().unwrap_or_default(),
          finding.message()
        );
      }
    }

    xrf_output::success!(
      output,
      "Built {} from {}: {} objects, {} artefact points, {} patrols, {} warnings",
      outcome.path,
      outcome.levels.join(", "),
      outcome.objects,
      outcome.artefact_points,
      outcome.patrols,
      outcome.report.count_findings()
    );
  }
}
