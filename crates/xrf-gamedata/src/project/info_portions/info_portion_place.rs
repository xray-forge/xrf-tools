use std::path::PathBuf;

/// Place that names an info portion: the reported file, and what in it names the portion, such as a section's key, a
/// dialog or a spawned object.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct InfoPortionPlace {
  pub(crate) path: PathBuf,
  pub(crate) context: String,
}
