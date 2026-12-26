use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_engine_target::XrayEngineChoice;

use crate::arguments::OptionalArgument;

/// `--engine` flag of a command that reads configs the engines read differently.
pub struct EngineTargetArgument;

impl EngineTargetArgument {
  const NAME: &'static str = "engine";

  /// Declares `--engine` on `command`.
  pub fn declare(command: Command) -> Command {
    command.arg(
      Arg::new(Self::NAME)
        .help(
          "Engine whose rules configs are read by: vanilla for the stock Call of Pripyat engine, extended for the \
            extended engine and its trees, auto to detect it from the tree",
        )
        .long(Self::NAME)
        .required(false)
        .value_name("ENGINE")
        .default_value(XrayEngineChoice::default().as_str())
        .value_parser(value_parser!(XrayEngineChoice)),
    )
  }

  /// Returns the engine to read configs as, or the default for a command without the flag.
  pub fn of(matches: &ArgMatches) -> XrayEngineChoice {
    OptionalArgument::read::<XrayEngineChoice>(matches, Self::NAME)
      .copied()
      .unwrap_or_default()
  }
}
