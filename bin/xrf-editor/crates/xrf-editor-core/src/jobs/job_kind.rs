use std::fmt::{Display, Formatter, Result as FormatterResult};

use serde::Serialize;

/// Kind of a job: its domain's plugin name, a dot and the operation, such as `archives.pack`.
///
/// Each domain declares its kinds under `@jobs` in its `ipc/domains.rs`, which adds the plugin name, so two domains
/// cannot share a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
pub struct JobKind(&'static str);

impl JobKind {
  /// Creates the kind with the wire name `name`.
  pub const fn new(name: &'static str) -> Self {
    Self(name)
  }

  pub const fn as_str(self) -> &'static str {
    self.0
  }
}

impl Display for JobKind {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatterResult {
    formatter.write_str(self.0)
  }
}
