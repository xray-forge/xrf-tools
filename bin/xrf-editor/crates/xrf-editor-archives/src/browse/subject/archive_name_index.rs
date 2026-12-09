use std::sync::OnceLock;

use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_collections::HashMap;
use xrf_vfs::XrayLogicalPath;

/// A volume set's files by engine identity, built on the first lookup that misses the authored name: a reference
/// written in another case or with other separators then costs one hash lookup rather than a walk of the name table.
#[derive(Clone, Debug, Default)]
pub struct ArchiveNameIndex {
  /// Engine identity to the position, in [`ArchiveProject::list_entries`], of the file the name table answers with.
  positions: OnceLock<HashMap<String, u32>>,
}

impl ArchiveNameIndex {
  /// The file `project` lists for an engine path, however the path is spelled; none for a directory or a path it does
  /// not hold.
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

  /// The name `project` lists an engine path's file under, however the path is spelled, or `path` as given where it
  /// lists no file there, so a read of it fails as a read of an absent name does.
  pub fn resolve<'a>(&self, project: &'a ArchiveProject, path: &'a str) -> &'a str {
    self.find(project, path).map_or(path, |descriptor| &descriptor.name)
  }

  /// Every row, directory records included, in merge order, so a later row overwrites what an earlier one indexed: a
  /// row the name table displaced is overwritten by the one that displaced it, and of two spellings of one identity the
  /// later answers, as the engine registers them.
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
