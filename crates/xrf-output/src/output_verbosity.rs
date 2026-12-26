/// Verbosity that decides which message kinds are delivered.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OutputVerbosity {
  #[default]
  Silent,
  Normal,
  Verbose,
}
