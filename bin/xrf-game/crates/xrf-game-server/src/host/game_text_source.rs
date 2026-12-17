use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_ltx::{LtxDocument, LtxDocumentSource};

/// A tree's configs with one more document standing at a path of its own under `configs`: a text held outside them,
/// such as a visual's user data, which X-Ray reads against the config directory,
/// so its includes resolve as a config's do.
pub(crate) struct GameTextSource<'a, S: LtxDocumentSource> {
  pub(crate) configs: S,
  /// The logical path the text stands at.
  pub(crate) path: &'a str,
  pub(crate) document: Arc<LtxDocument>,
}

impl<S: LtxDocumentSource> LtxDocumentSource for GameTextSource<'_, S> {
  fn read_document(&self, logical_path: &str) -> XrfResult<Option<Arc<LtxDocument>>> {
    if logical_path.eq_ignore_ascii_case(self.path) {
      Ok(Some(Arc::clone(&self.document)))
    } else {
      self.configs.read_document(logical_path)
    }
  }

  fn resolve_include(&self, directory: &str, statement: &str) -> XrfResult<Vec<String>> {
    self.configs.resolve_include(directory, statement)
  }

  fn list_file_names(&self, directory: &str) -> XrfResult<Vec<String>> {
    self.configs.list_file_names(directory)
  }
}
