use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_asset_pipeline::AssetPattern;

/// An option naming files of a gamedata by pattern.
pub(crate) struct AssetPatternArgument {
  name: &'static str,
}

impl AssetPatternArgument {
  /// `--exclude`, on a command that can leave files out.
  pub(crate) const EXCLUDE: Self = Self { name: "exclude" };

  /// `--keep`, on a command that can hold files as they are.
  pub(crate) const KEEP: Self = Self { name: "keep" };

  /// Declares the option on `command`, `help` saying what naming a file means to it.
  pub(crate) fn declare(&self, command: Command, help: &str) -> Command {
    command.arg(
      Arg::new(self.name)
        .help(format!(
          "{help}. Names a file, or a directory with all it holds, one * in its last name standing for any text, such as \
           levels/mp_* or shaders/r3/*.ps; repeat for several"
        ))
        .long(self.name)
        .value_name("PATTERN")
        .action(ArgAction::Append)
        .value_parser(value_parser!(AssetPattern)),
    )
  }

  /// What the command was given, or none where it was not.
  pub(crate) fn of(&self, matches: &ArgMatches) -> Option<Vec<AssetPattern>> {
    matches
      .get_many::<AssetPattern>(self.name)
      .map(|patterns| patterns.cloned().collect())
  }
}
