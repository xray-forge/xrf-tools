use std::any::Any;

use clap::ArgMatches;
use clap::parser::ValueSource;

/// A flag as whoever runs the command gave it.
pub(crate) struct GivenArgument;

impl GivenArgument {
  /// The value `name` was given, or `None` where it stands at its default.
  pub(crate) fn get<T: Any + Clone + Send + Sync>(matches: &ArgMatches, name: &str) -> Option<T> {
    (matches.value_source(name) == Some(ValueSource::CommandLine))
      .then(|| matches.get_one::<T>(name).cloned())
      .flatten()
  }
}
