use crate::input::{XrayInput, XrayInputAnswer, XrayInputKind};
use crate::path::XrayLogicalPath;
use crate::search::XrayLookupScope;
use crate::vfs::XrayVfs;

impl XrayVfs {
  /// Returns the current answer to an input; a different answer later means the input changed.
  ///
  /// The answer to a listing changes only when a file below it is created or deleted, not when one is modified, so
  /// sizes and contents are not tracked.
  pub fn answer_input(&self, input: &XrayInput) -> XrayInputAnswer {
    let scopes: &[XrayLookupScope] = input.get_key().get_scopes();

    match input.get_kind() {
      XrayInputKind::File(logical_path) => scopes
        .iter()
        .find_map(|scope| self.get_winner_in_scope(scope, logical_path.as_str()))
        .map(|(mount, _)| XrayInputAnswer {
          source: Some(mount.get_id()),
          revision: self.get_revisions().get_file(mount.get_id(), logical_path.as_str()),
        })
        .unwrap_or_default(),
      XrayInputKind::Listing(directory) => {
        let directory: &str = directory.as_ref().map_or("", XrayLogicalPath::as_str);

        XrayInputAnswer {
          source: None,
          revision: scopes
            .iter()
            .flat_map(|scope| self.mounts_in(scope))
            .map(|mount| self.get_revisions().get_directory(mount.get_id(), directory))
            .max()
            .unwrap_or_default(),
        }
      }
    }
  }
}
