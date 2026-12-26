use serde::Serialize;

/// Kind of a variable: who sets it and when it is read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EnvFlagKind {
  /// Read by a running binary, set by whoever starts it.
  Runtime,
  /// Read by a third-party library; the application only reports it.
  PassThrough,
  /// Read while the workspace builds, by a build script, `cargo make` or CI.
  Build,
}

impl EnvFlagKind {
  /// Returns whether a running binary reads the variable.
  pub fn is_read_at_run(self) -> bool {
    matches!(self, Self::Runtime | Self::PassThrough)
  }
}
