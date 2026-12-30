use std::sync::Arc;

use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_dltx::DltxDialect;
use xrf_ltx::LtxDialect;

use crate::arguments::OptionalArgument;

/// `--dltx` flag of a command that resolves game configs.
pub struct LtxDialectArgument;

impl LtxDialectArgument {
  pub const NAME: &'static str = "dltx";

  /// Declares `--dltx` on `command`.
  pub fn declare(command: Command) -> Command {
    command.arg(
      Arg::new(Self::NAME)
        .help("Resolve configs with DLTX, the extended engine's patch dialect, which applies mod_<base>_*.ltx files")
        .long(Self::NAME)
        .required(false)
        .action(ArgAction::SetTrue),
    )
  }

  /// Returns the dialect to resolve configs with: standard LTX when the flag is absent or not declared.
  pub fn of(matches: &ArgMatches) -> Arc<dyn LtxDialect> {
    DltxDialect::select(Self::is_dltx(matches))
  }

  /// Returns whether the patch dialect was requested; false for a command without the flag.
  pub fn is_dltx(matches: &ArgMatches) -> bool {
    OptionalArgument::read::<bool>(matches, Self::NAME) == Some(&true)
  }
}
