use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_asset_pipeline::AssetExclusion;

/// `--exclude`, on a command that can leave files of a gamedata out.
pub(crate) struct ExcludeArgument;

impl ExcludeArgument {
  const NAME: &'static str = "exclude";

  /// Declares `--exclude` on `command`, `help` saying what leaving a file out means to it.
  pub(crate) fn declare(command: Command, help: &str) -> Command {
    command.arg(
      Arg::new(Self::NAME)
        .help(format!(
          "{help}. Names a file, or a directory with all it holds, its last name ending in * for every name starting so, \
           such as levels/mp_*; repeat for several"
        ))
        .long(Self::NAME)
        .value_name("PATTERN")
        .action(ArgAction::Append)
        .value_parser(value_parser!(AssetExclusion)),
    )
  }

  /// What the command was asked to leave out, or none where it was not asked.
  pub(crate) fn of(matches: &ArgMatches) -> Option<Vec<AssetExclusion>> {
    matches
      .get_many::<AssetExclusion>(Self::NAME)
      .map(|excluded| excluded.cloned().collect())
  }
}
