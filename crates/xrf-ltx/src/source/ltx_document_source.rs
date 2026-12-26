use std::sync::Arc;

use xrf_error::XrfResult;

use crate::document::LtxDocument;

/// Source of the configs a dialect resolves.
pub trait LtxDocumentSource {
  /// Reads one config as a parsed document, or returns `None` when it does not exist.
  ///
  /// A missing config is not an error, since a generated one may not be built yet; a caller that requires it checks
  /// itself.
  fn read_document(&self, logical_path: &str) -> XrfResult<Option<Arc<LtxDocument>>>;

  /// Returns the files an `#include` statement names, resolved against `directory`.
  ///
  /// A statement with `*` expands to every match, sorted so merge order does not depend on directory order. One without
  /// it expands to itself, whether or not the file exists.
  fn resolve_include(&self, directory: &str, statement: &str) -> XrfResult<Vec<String>>;

  /// Returns every file name directly in `directory`; DLTX uses it to find the files that patch a root.
  fn list_file_names(&self, directory: &str) -> XrfResult<Vec<String>>;
}
