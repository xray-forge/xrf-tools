use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_asset_pipeline::AssetPattern;

/// Option that names gamedata files by pattern.
pub(crate) struct AssetPatternArgument {
  name: &'static str,
}

impl AssetPatternArgument {
  /// `--exclude`, on a command that can leave files out.
  pub(crate) const EXCLUDE: Self = Self { name: "exclude" };

  /// `--keep`, on a command that can keep files as they are.
  pub(crate) const KEEP: Self = Self { name: "keep" };

  /// Declares the option on `command`; `help` opens its help text with the effect of naming a file.
  pub(crate) fn declare(&self, command: Command, help: &str) -> Command {
    command.arg(
      Arg::new(self.name)
        .help(format!(
          "{help}. A pattern names a file, or a directory with everything in it. One * in its last name matches any \
            text, such as levels/mp_* or shaders/r3/*.ps. Repeatable"
        ))
        .long(self.name)
        .value_name("PATTERN")
        .action(ArgAction::Append)
        .value_parser(value_parser!(AssetPattern)),
    )
  }

  /// Returns the given patterns, or `None` when the option was not given.
  pub(crate) fn of(&self, matches: &ArgMatches) -> Option<Vec<AssetPattern>> {
    matches
      .get_many::<AssetPattern>(self.name)
      .map(|patterns| patterns.cloned().collect())
  }
}
