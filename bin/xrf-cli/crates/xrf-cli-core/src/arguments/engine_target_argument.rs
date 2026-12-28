use clap::builder::{PossibleValue, PossibleValuesParser, TypedValueParser};
use clap::{Arg, ArgMatches, Command};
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
        .help("Engine to read the configs as")
        .long(Self::NAME)
        .required(false)
        .value_name("ENGINE")
        .default_value(XrayEngineChoice::default().as_str())
        .value_parser(
          PossibleValuesParser::new(
            XrayEngineChoice::ALL
              .iter()
              .map(|choice| PossibleValue::new(choice.as_str()).help(Self::get_choice_help(*choice))),
          )
          .try_map(|name| name.parse::<XrayEngineChoice>()),
        ),
    )
  }

  fn get_choice_help(choice: XrayEngineChoice) -> &'static str {
    match choice {
      XrayEngineChoice::Auto => "The engine detected from the tree",
      XrayEngineChoice::Vanilla => "The stock Call of Pripyat engine",
      XrayEngineChoice::Extended => "The extended engine and its trees",
    }
  }

  /// Returns the engine to read configs as, or the default for a command without the flag.
  pub fn of(matches: &ArgMatches) -> XrayEngineChoice {
    OptionalArgument::read::<XrayEngineChoice>(matches, Self::NAME)
      .copied()
      .unwrap_or_default()
  }
}
