use clap::ArgMatches;

/// Reads an argument that only some commands declare.
pub(crate) struct OptionalArgument;

impl OptionalArgument {
  /// Returns the value of the argument `name`, or `None` when the command does not declare it or the caller gave none.
  pub(crate) fn read<'a, T: Clone + Send + Sync + 'static>(matches: &'a ArgMatches, name: &str) -> Option<&'a T> {
    matches.try_get_one::<T>(name).ok().flatten()
  }
}
