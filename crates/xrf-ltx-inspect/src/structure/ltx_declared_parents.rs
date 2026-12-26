use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_ltx::{LtxDocumentSource, fold_section_name};

use crate::structure::LtxDocumentScan;

/// Parents that section headers declare, cached per declaring config.
///
/// Resolving flattens inheritance, so the headers are the only place parents survive.
#[derive(Debug, Default)]
pub(crate) struct LtxDeclaredParents {
  by_config: HashMap<String, HashMap<String, Vec<String>>>,
}

impl LtxDeclaredParents {
  /// Returns the parents a section's header names, or none when `origin` is missing or no longer declares the section.
  ///
  /// # Errors
  ///
  /// Returns an error when the declaring config cannot be read back.
  pub(crate) fn of(&mut self, source: &dyn LtxDocumentSource, origin: &str, section: &str) -> XrfResult<Vec<String>> {
    if !self.by_config.contains_key(origin) {
      let headers: HashMap<String, Vec<String>> = match source.read_document(origin)? {
        Some(document) => LtxDocumentScan::list_section_parents(&document),
        None => HashMap::new(),
      };

      self.by_config.insert(String::from(origin), headers);
    }

    Ok(
      self
        .by_config
        .get(origin)
        .and_then(|headers| headers.get(&*fold_section_name(section)))
        .cloned()
        .unwrap_or_default(),
    )
  }
}
