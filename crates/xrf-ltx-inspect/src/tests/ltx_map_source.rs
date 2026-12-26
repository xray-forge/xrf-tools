use std::cell::Cell;
use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_ltx::{
  LTX_SYMBOL_INCLUDE_WILDCARD, Ltx, LtxDialect, LtxDocument, LtxDocumentSource, LtxResolution, LtxResolveRequest,
  LtxStandardDialect,
};

/// [`LtxDocumentSource`] over configs held in memory, parsed on every read so one that does not parse can be held too.
#[derive(Debug, Default)]
pub(crate) struct LtxMapSource {
  contents: BTreeMap<String, String>,
  /// Number of documents read, which shows whether a reader caches.
  reads: Cell<usize>,
}

impl LtxMapSource {
  /// Creates a source from `(logical path, contents)` pairs, lowercasing paths as the engine does.
  pub(crate) fn new(files: &[(&str, &str)]) -> Self {
    Self {
      contents: files
        .iter()
        .map(|(path, contents)| (path.to_lowercase(), String::from(*contents)))
        .collect(),
      reads: Cell::new(0),
    }
  }

  /// Resolves a root under standard LTX, recording origins.
  pub(crate) fn resolve(&self, root: &str) -> XrfResult<LtxResolution> {
    LtxStandardDialect.resolve(root, self, LtxResolveRequest::with_provenance())
  }

  /// Returns the number of documents read so far.
  pub(crate) fn reads(&self) -> usize {
    self.reads.get()
  }

  /// Returns the directory of a logical path, empty for a top-level name.
  fn directory_of(logical_path: &str) -> &str {
    match logical_path.rsplit_once('\\') {
      Some((directory, _)) => directory,
      None => "",
    }
  }

  /// Returns the file name of a logical path.
  fn file_name_of(logical_path: &str) -> &str {
    match logical_path.rsplit_once('\\') {
      Some((_, name)) => name,
      None => logical_path,
    }
  }

  /// Returns whether `name` matches a mask with at most one `*`.
  fn matches(name: &str, mask: &str) -> bool {
    match mask.split_once(LTX_SYMBOL_INCLUDE_WILDCARD) {
      Some((prefix, suffix)) => {
        name.len() >= prefix.len() + suffix.len() && name.starts_with(prefix) && name.ends_with(suffix)
      }
      None => name == mask,
    }
  }
}

impl LtxDocumentSource for LtxMapSource {
  fn read_document(&self, logical_path: &str) -> XrfResult<Option<Arc<LtxDocument>>> {
    self.reads.set(self.reads.get() + 1);

    match self.contents.get(&logical_path.to_lowercase()) {
      Some(contents) => Ok(Some(Arc::new(Ltx::read_document_from_str(contents)?))),
      None => Ok(None),
    }
  }

  fn resolve_include(&self, directory: &str, statement: &str) -> XrfResult<Vec<String>> {
    let joined: String = if directory.is_empty() {
      String::from(statement)
    } else {
      format!("{directory}\\{statement}")
    }
    .to_lowercase();

    if !statement.contains(LTX_SYMBOL_INCLUDE_WILDCARD) {
      return Ok(vec![joined]);
    }

    let mask_directory: &str = Self::directory_of(&joined);
    let mask: &str = Self::file_name_of(&joined);

    // Sorted, because the engine's file table is ordered and merge order must not depend on iteration order.
    let mut matched: Vec<String> = self
      .contents
      .keys()
      .filter(|path| Self::directory_of(path) == mask_directory)
      .filter(|path| Self::matches(Self::file_name_of(path), mask))
      .cloned()
      .collect();

    matched.sort();

    Ok(matched)
  }

  fn list_file_names(&self, directory: &str) -> XrfResult<Vec<String>> {
    let directory: String = directory.to_lowercase();

    let mut names: Vec<String> = self
      .contents
      .keys()
      .filter(|path| Self::directory_of(path) == directory)
      .map(|path| String::from(Self::file_name_of(path)))
      .collect();

    names.sort();

    Ok(names)
  }
}
