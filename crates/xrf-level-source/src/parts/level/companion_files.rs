use xrf_error::XrfResult;
use xrf_vfs::XraySearch;

use crate::level::{LevelSource, UnreadableLevelFile};
use crate::report::LevelReport;

/// Reads the companion files of a level, and keeps those that do not read.
pub(crate) struct CompanionFiles<'a> {
  pub(crate) source: &'a LevelSource,
  pub(crate) search: &'a XraySearch,
  pub(crate) unreadable: Vec<UnreadableLevelFile>,
}

impl CompanionFiles<'_> {
  /// Reads the file `name`; `None` when it is missing or does not read, the latter logged and kept.
  pub(crate) fn read<T>(&mut self, name: &'static str, parse: impl FnOnce(Vec<u8>) -> XrfResult<T>) -> Option<T> {
    self
      .source
      .read_optional_file(self.search, name)
      .and_then(|bytes| {
        bytes
          .map(parse)
          .transpose()
          .map_err(|error| self.source.create_read_error(name, &error))
      })
      .inspect_err(|error| {
        LevelReport::unreadable_placements(self.source, error);
        self.unreadable.push(UnreadableLevelFile {
          name,
          reason: error.to_string(),
        });
      })
      .ok()
      .flatten()
  }
}
