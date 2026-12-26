use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_fs::HostLinkPolicy;

use crate::arguments::OptionalArgument;

/// `--refuse-links` flag of a command that writes data-named files below a destination.
pub struct LinkPolicyArgument;

impl LinkPolicyArgument {
  const NAME: &'static str = "refuse-links";

  /// Declares `--refuse-links` on `command`.
  pub fn declare(command: Command) -> Command {
    command.arg(
      Arg::new(Self::NAME)
        .help("Refuse to write through links or junctions that exist below the destination, instead of following them")
        .long(Self::NAME)
        .required(false)
        .action(ArgAction::SetTrue),
    )
  }

  /// Returns the link policy; links are followed when the flag is absent or not declared.
  pub fn of(matches: &ArgMatches) -> HostLinkPolicy {
    match OptionalArgument::read::<bool>(matches, Self::NAME) {
      Some(true) => HostLinkPolicy::Refuse,
      _ => HostLinkPolicy::Follow,
    }
  }
}
