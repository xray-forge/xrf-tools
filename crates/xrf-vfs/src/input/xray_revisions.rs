use xrf_collections::HashMap;

use crate::input::XrayRevision;
use crate::mount::XrayMountId;

/// Revisions of a snapshot's loose files and indexed directories, stored only past [`XrayRevision::MOUNTED`].
#[derive(Clone, Debug, Default)]
pub(crate) struct XrayRevisions {
  files: HashMap<XrayMountId, HashMap<String, XrayRevision>>,
  directories: HashMap<XrayMountId, HashMap<String, XrayRevision>>,
}

impl XrayRevisions {
  /// Returns the revision that last changed a mount's copy of a normalized logical path.
  pub(crate) fn get_file(&self, mount: XrayMountId, logical_path: &str) -> XrayRevision {
    Self::get(&self.files, mount, logical_path)
  }

  /// Returns the revision that last created or deleted anything under a normalized directory, empty for the root.
  pub(crate) fn get_directory(&self, mount: XrayMountId, directory: &str) -> XrayRevision {
    Self::get(&self.directories, mount, directory)
  }

  /// Sets the revision of a mount's copy of a normalized logical path.
  pub(crate) fn set_file(&mut self, mount: XrayMountId, logical_path: &str, revision: XrayRevision) {
    self
      .files
      .entry(mount)
      .or_default()
      .insert(logical_path.to_owned(), revision);
  }

  /// Sets the revision of every directory above a normalized logical path, the logical root included.
  pub(crate) fn set_directories_above(&mut self, mount: XrayMountId, logical_path: &str, revision: XrayRevision) {
    let directories: &mut HashMap<String, XrayRevision> = self.directories.entry(mount).or_default();

    directories.insert(String::new(), revision);

    for (index, _) in logical_path.match_indices('\\') {
      directories.insert(logical_path[..index].to_owned(), revision);
    }
  }

  fn get(
    revisions: &HashMap<XrayMountId, HashMap<String, XrayRevision>>,
    mount: XrayMountId,
    path: &str,
  ) -> XrayRevision {
    revisions
      .get(&mount)
      .and_then(|paths| paths.get(path))
      .copied()
      .unwrap_or_default()
  }
}
