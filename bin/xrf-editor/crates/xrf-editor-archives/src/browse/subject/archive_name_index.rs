use std::sync::OnceLock;

use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_collections::HashMap;
use xrf_vfs::XrayLogicalPath;

/// Index of a volume set's files by engine path, for references whose case or separators differ from the volume's.
///
/// The first lookup that misses the authored name builds it.
#[derive(Clone, Debug, Default)]
pub struct ArchiveNameIndex {
  /// Positions in [`ArchiveProject::list_entries`] of the winning files, by engine path.
  positions: OnceLock<HashMap<String, u32>>,
}

impl ArchiveNameIndex {
  /// Finds the file of `project` at an engine path in any spelling. Returns `None` for a directory or an unknown path.
  pub fn find<'a>(&self, project: &'a ArchiveProject, path: &str) -> Option<&'a ArchiveFileDescriptor> {
    let descriptor: &ArchiveFileDescriptor = match project.find_file(path) {
      Some(descriptor) => descriptor,
      None => {
        let identity: XrayLogicalPath = XrayLogicalPath::new(path).ok()?;
        let position: u32 = *self
          .positions
          .get_or_init(|| Self::index(project))
          .get(identity.as_str())?;

        project.get_entry(position)?
      }
    };

    (!descriptor.is_directory).then_some(descriptor)
  }

  /// Returns the name under which `project` lists the file at `path`, in any spelling.
  ///
  /// Returns `path` itself when there is no such file, so that reading it fails as reading an unknown name does.
  pub fn resolve<'a>(&self, project: &'a ArchiveProject, path: &'a str) -> &'a str {
    self.find(project, path).map_or(path, |descriptor| &descriptor.name)
  }

  /// Indexes every file row in merge order, directories left out, so a later row replaces an earlier one with the same
  /// engine path, as when the engine registers them.
  fn index(project: &ArchiveProject) -> HashMap<String, u32> {
    (0u32..)
      .zip(project.list_entries())
      .filter(|(_, descriptor)| !descriptor.is_directory)
      .filter_map(|(position, descriptor)| {
        Some((
          XrayLogicalPath::new(&descriptor.name).ok()?.as_str().to_owned(),
          position,
        ))
      })
      .collect()
  }
}
