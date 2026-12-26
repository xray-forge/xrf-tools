use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxDocument, LtxDocumentSource};

use crate::load::dltx_source_path::DltxSourcePath;

#[derive(Debug, Default)]
pub(crate) struct DltxMapSource {
  documents: BTreeMap<String, Arc<LtxDocument>>,
}

impl DltxMapSource {
  /// Builds a source from `(logical path, contents)` pairs, lowercasing the paths as the engine's file table does.
  ///
  /// # Errors
  ///
  /// Returns an error when any of the contents does not parse.
  pub(crate) fn new(files: &[(&str, &str)]) -> XrfResult<Self> {
    let mut documents: BTreeMap<String, Arc<LtxDocument>> = BTreeMap::new();

    for (path, contents) in files {
      documents.insert(path.to_lowercase(), Arc::new(Ltx::read_document_from_str(contents)?));
    }

    Ok(Self { documents })
  }

  fn matches(name: &str, mask: &str) -> bool {
    match mask.split_once('*') {
      Some((prefix, suffix)) => {
        name.len() >= prefix.len() + suffix.len() && name.starts_with(prefix) && name.ends_with(suffix)
      }
      None => name == mask,
    }
  }
}

impl LtxDocumentSource for DltxMapSource {
  fn read_document(&self, logical_path: &str) -> XrfResult<Option<Arc<LtxDocument>>> {
    Ok(self.documents.get(&logical_path.to_lowercase()).cloned())
  }

  fn resolve_include(&self, directory: &str, statement: &str) -> XrfResult<Vec<String>> {
    let joined: String = if directory.is_empty() {
      String::from(statement)
    } else {
      format!("{directory}\\{statement}")
    }
    .to_lowercase();

    if !statement.contains('*') {
      return Ok(vec![joined]);
    }

    let mask_directory: &str = DltxSourcePath::directory_of(&joined);
    let mask: &str = DltxSourcePath::file_name_of(&joined);

    // Sorted like the engine's file table.
    let mut matched: Vec<String> = self
      .documents
      .keys()
      .filter(|path| DltxSourcePath::directory_of(path) == mask_directory)
      .filter(|path| Self::matches(DltxSourcePath::file_name_of(path), mask))
      .cloned()
      .collect();

    matched.sort();

    Ok(matched)
  }

  fn list_file_names(&self, directory: &str) -> XrfResult<Vec<String>> {
    let directory: String = directory.to_lowercase();

    let mut names: Vec<String> = self
      .documents
      .keys()
      .filter(|path| DltxSourcePath::directory_of(path) == directory)
      .map(|path| String::from(DltxSourcePath::file_name_of(path)))
      .collect();

    names.sort();

    Ok(names)
  }
}
