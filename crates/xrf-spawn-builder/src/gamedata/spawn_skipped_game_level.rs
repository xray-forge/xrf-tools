/// A `[levels]` entry the build skips; xrAI's `read_levels` prints a message for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SpawnSkippedGameLevel {
  pub(crate) section: String,
  /// Directory name, `None` when the section has none.
  pub(crate) name: Option<String>,
  pub(crate) reason: String,
}
