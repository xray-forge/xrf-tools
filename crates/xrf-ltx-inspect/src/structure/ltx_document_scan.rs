use std::borrow::Cow;

use xrf_collections::HashMap;
use xrf_ltx::{LtxDocument, LtxItemKind, fold_section_name};

/// Finds statements inside one document, comparing section names without regard to case.
///
/// A section's body is everything between its header and the next one.
pub(crate) struct LtxDocumentScan {}

impl LtxDocumentScan {
  /// Returns the line of the first header naming `section`.
  pub(crate) fn find_section_header_line(document: &LtxDocument, section: &str) -> Option<u32> {
    Self::find_section_header(document, section).map(|index| document.get_items()[index].span.line)
  }

  /// Returns the line of a field in a section's body, or `None` when the section does not write it itself.
  pub(crate) fn find_section_key_line(document: &LtxDocument, section: &str, field: &str) -> Option<u32> {
    let start: usize = Self::find_section_header(document, section)?;

    for item in &document.get_items()[start + 1..] {
      match &item.kind {
        LtxItemKind::Section { .. } => return None,
        LtxItemKind::Key { name, .. } if &**name == field => return Some(item.span.line),
        _ => {}
      }
    }

    None
  }

  /// Returns the parents each header names, keyed by folded section name.
  pub(crate) fn list_section_parents(document: &LtxDocument) -> HashMap<String, Vec<String>> {
    let mut parents: HashMap<String, Vec<String>> = HashMap::new();

    for item in document.get_items() {
      if let LtxItemKind::Section {
        name,
        parents: declared,
        ..
      } = &item.kind
      {
        parents.insert(
          fold_section_name(name).into_owned(),
          declared.iter().map(|parent| String::from(&**parent)).collect(),
        );
      }
    }

    parents
  }

  /// Returns the statement index of the first header naming `section`.
  fn find_section_header(document: &LtxDocument, section: &str) -> Option<usize> {
    let section: Cow<'_, str> = fold_section_name(section);

    document.get_items().iter().position(|item| match &item.kind {
      LtxItemKind::Section { name, .. } => fold_section_name(name) == section,
      _ => false,
    })
  }
}
