use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_vfs::{XrayMountMode, XraySearch, XraySearchPlan};

/// Search of a tree of models and the further roots given for it.
pub(crate) struct ModelSearch;

impl ModelSearch {
  /// Opens the search: the models' own tree, then each of `roots`.
  ///
  /// # Errors
  ///
  /// Returns an error when a root is not there or cannot be read as one.
  pub(crate) fn open(tree: Option<&Path>, roots: &[PathBuf]) -> XrfResult<XraySearch> {
    let mut plan: XraySearchPlan = XraySearchPlan::new();

    if let Some(tree) = tree {
      plan = plan.with_root_mode("tree", tree, XrayMountMode::Directory)?;
    }

    for root in roots {
      if !root.exists() {
        return Err(XrfError::not_found(format!(
          "No root to search at {}",
          format_path(root)
        )));
      }

      plan = plan.with_root(root.display().to_string(), root)?;
    }

    plan.open()
  }
}
