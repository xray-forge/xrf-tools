use std::path::{Path, PathBuf};

use xrf_editor_core::TauriResult;
use xrf_editor_core::jobs::JobResource;

use crate::project::TranslationProjects;

/// Keeps a format off files an open editor holds, since a later save would write its old content back.
pub struct TranslationFormatGuard;

impl TranslationFormatGuard {
  /// Refuses `directory` while an open project overlaps it.
  ///
  /// # Errors
  ///
  /// Returns an error naming the open project's root, or one saying why a path cannot be resolved.
  pub fn require_none_over(projects: &TranslationProjects, directory: &Path) -> TauriResult<()> {
    let target: PathBuf = JobResource::resolve_path(directory)?;

    for root in projects
      .list_opened()
      .iter()
      .flat_map(|project| project.roots.roots.clone())
    {
      let open: PathBuf = JobResource::resolve_path(&root.path)?;

      if target.starts_with(&open) || open.starts_with(&target) {
        return Err(format!(
          "Close the open translations project at '{}' before formatting '{}': the editor holds unsaved views of those files.",
          root.path.display(),
          directory.display()
        ));
      }
    }

    Ok(())
  }
}
