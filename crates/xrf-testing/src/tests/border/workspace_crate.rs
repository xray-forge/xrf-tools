use std::process::{Command, Output};

use serde::Deserialize;

use crate::tests::border::crate_dependency::CrateDependency;

/// A crate of the workspace with its dependencies, as `cargo metadata` lists it.
#[derive(Clone, Deserialize)]
pub(super) struct WorkspaceCrate {
  pub(super) name: String,
  pub(super) dependencies: Vec<CrateDependency>,
}

#[derive(Deserialize)]
struct WorkspaceMetadata {
  packages: Vec<WorkspaceCrate>,
}

impl WorkspaceCrate {
  pub(super) fn list_workspace() -> Vec<Self> {
    let output: Output = Command::new(env!("CARGO"))
      .args([
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--locked",
        "--offline",
        "--manifest-path",
        concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
      ])
      .output()
      .expect("cargo metadata starts");

    assert!(
      output.status.success(),
      "cargo metadata failed with {}:\n{}",
      output.status,
      String::from_utf8_lossy(&output.stderr)
    );

    serde_json::from_slice::<WorkspaceMetadata>(&output.stdout)
      .expect("cargo metadata answers in its format")
      .packages
  }

  /// Returns whether the crate uses `name` outside its tests and benches.
  pub(super) fn is_using(&self, name: &str) -> bool {
    self
      .dependencies
      .iter()
      .any(|dependency| dependency.name == name && !dependency.is_dev())
  }

  /// Returns whether the crate uses `name` in its tests and benches alone.
  pub(super) fn is_testing_with(&self, name: &str) -> bool {
    !self.is_using(name) && self.dependencies.iter().any(|dependency| dependency.name == name)
  }
}
