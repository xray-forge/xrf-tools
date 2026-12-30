use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};

use crate::document::LtxDocument;
use crate::source::LtxIncludeMask;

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

  /// Returns whether a config exists, or is absent for a reason the source knows: a build generates it, or the source
  /// leaves it out. By default, whether it can be found, broken or not.
  fn is_accounted_for(&self, logical_path: &str) -> XrfResult<bool> {
    match self.read_document(logical_path) {
      Ok(document) => Ok(document.is_some()),
      Err(XrfError::Syntax { .. }) => Ok(true),
      Err(error) => Err(error),
    }
  }

  /// Returns whether an `#include` statement of a config in `directory` names a file that is missing, which stops the
  /// engine. A mask never does, as it may match nothing.
  fn is_include_missing(&self, directory: &str, statement: &str) -> XrfResult<bool> {
    if LtxIncludeMask::is_mask(statement) {
      return Ok(false);
    }

    for path in self.resolve_include(directory, statement)? {
      if !self.is_accounted_for(&path)? {
        return Ok(true);
      }
    }

    Ok(false)
  }

  /// Returns every file name directly in `directory`; DLTX uses it to find the files that patch a root.
  fn list_file_names(&self, directory: &str) -> XrfResult<Vec<String>>;
}
