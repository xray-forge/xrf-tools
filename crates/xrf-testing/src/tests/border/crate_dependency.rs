use serde::Deserialize;

/// One dependency of a workspace crate, as `cargo metadata` lists it.
#[derive(Clone, Deserialize)]
pub(super) struct CrateDependency {
  pub(super) name: String,
  /// `dev` or `build`; `None` for a normal dependency.
  pub(super) kind: Option<String>,
  pub(super) optional: bool,
}

impl CrateDependency {
  pub(super) fn is_dev(&self) -> bool {
    self.kind.as_deref() == Some("dev")
  }

  /// Returns the manifest table the dependency is written in.
  pub(super) fn get_table(&self) -> &'static str {
    match self.kind.as_deref() {
      Some("dev") => "[dev-dependencies]",
      Some("build") => "[build-dependencies]",
      _ => "[dependencies]",
    }
  }
}
