use std::any::Any;

use clap::ArgMatches;
use clap::parser::ValueSource;

/// Lookup of flags given on the command line, as opposed to their defaults.
pub(crate) struct GivenArgument;

impl GivenArgument {
  /// Returns the value given for `name`, or `None` when it stands at its default.
  pub(crate) fn get<T: Any + Clone + Send + Sync>(matches: &ArgMatches, name: &str) -> Option<T> {
    (matches.value_source(name) == Some(ValueSource::CommandLine))
      .then(|| matches.get_one::<T>(name).cloned())
      .flatten()
  }
}
