use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{
  LTX_SCHEME_FIELD, LTX_SYMBOL_INCLUDE_WILDCARD, Ltx, LtxDocument, LtxDocumentSource, LtxItemKind, LtxResolution,
  LtxSectionSchemes, Section,
};

use crate::structure::{
  LtxFileStructure, LtxStructureEntry, LtxStructureInclude, LtxStructureParent, LtxStructureParseError,
  LtxStructureScheme, LtxStructureSection,
};

/// Reads one config as written, judged against a resolution, for [`crate::LtxRootReader`].
pub(crate) struct LtxStructureReader {}

impl LtxStructureReader {
  /// Returns one config as written, or only its parse error when it does not parse.
  pub(crate) fn read_structure(
    resolution: &LtxResolution,
    source: &dyn LtxDocumentSource,
    declarations: Option<&LtxSectionSchemes>,
    path: &str,
    entry_points: &[String],
  ) -> XrfResult<LtxFileStructure> {
    let document: Arc<LtxDocument> = match source.read_document(path) {
      Ok(Some(document)) => document,
      Ok(None) => {
        return Err(XrfError::invalid(format!(
          "Failed to read ltx structure, '{path}' is not in scope"
        )));
      }
      Err(XrfError::Syntax { line, col, message }) => {
        return Ok(LtxFileStructure {
          entry_points: entry_points.to_vec(),
          includes: Vec::new(),
          parse_error: Some(LtxStructureParseError::new(line, col, message)),
          path: String::from(path),
          root_entries: Vec::new(),
          sections: Vec::new(),
        });
      }
      Err(error) => return Err(error),
    };

    Ok(LtxFileStructure {
      entry_points: entry_points.to_vec(),
      includes: Self::read_includes(source, path, &document)?,
      parse_error: None,
      path: String::from(path),
      root_entries: Self::read_root_entries(&document),
      sections: Self::read_sections(resolution, declarations, &document),
    })
  }

  /// Returns every section header, with the parents and scheme the resolution gives it.
  fn read_sections(
    resolution: &LtxResolution,
    declarations: Option<&LtxSectionSchemes>,
    document: &LtxDocument,
  ) -> Vec<LtxStructureSection> {
    let mut sections: Vec<LtxStructureSection> = Vec::new();

    for item in document.get_items() {
      let LtxItemKind::Section {
        name,
        operation,
        parents,
        ..
      } = &item.kind
      else {
        continue;
      };

      sections.push(LtxStructureSection {
        line: item.span.line,
        name: String::from(&**name),
        operation: String::from(operation.as_prefix()),
        parents: parents
          .iter()
          .map(|parent| LtxStructureParent {
            name: String::from(&**parent),
            resolves: resolution.ltx.section(parent).is_some(),
          })
          .collect(),
        scheme: Self::read_scheme(resolution, declarations, name),
      });
    }

    sections
  }

  /// Returns the keys written before the first section header, in file order.
  fn read_root_entries(document: &LtxDocument) -> Vec<LtxStructureEntry> {
    let mut entries: Vec<LtxStructureEntry> = Vec::new();

    for item in document.get_items() {
      match &item.kind {
        LtxItemKind::Section { .. } => break,
        LtxItemKind::Key { name, value, .. } => entries.push(LtxStructureEntry {
          has_value: value.is_some(),
          line: item.span.line,
          name: String::from(&**name),
        }),
        _ => {}
      }
    }

    entries
  }

  /// Returns the scheme a section is bound to, directly or by inheritance.
  fn read_scheme(
    resolution: &LtxResolution,
    declarations: Option<&LtxSectionSchemes>,
    section: &str,
  ) -> Option<LtxStructureScheme> {
    let resolved: &Section = resolution.ltx.section(section)?;
    let name: &str = resolved.get(LTX_SCHEME_FIELD)?;

    Some(LtxStructureScheme {
      is_declared: declarations.is_some_and(|declarations| declarations.contains_key(name)),
      name: String::from(name),
    })
  }

  /// Returns every `#include` with the configs it reached, none when it reached nothing.
  fn read_includes(
    source: &dyn LtxDocumentSource,
    path: &str,
    document: &LtxDocument,
  ) -> XrfResult<Vec<LtxStructureInclude>> {
    let directory: &str = Ltx::directory_of(path);
    let mut includes: Vec<LtxStructureInclude> = Vec::new();

    for item in document.get_items() {
      let LtxItemKind::Include { path: statement, .. } = &item.kind else {
        continue;
      };

      includes.push(LtxStructureInclude {
        line: item.span.line,
        resolved: Self::resolve_reached(source, directory, statement)?,
        statement: String::from(&**statement),
      });
    }

    Ok(includes)
  }

  /// Returns the configs one `#include` statement reached.
  ///
  /// A wildcard already expands to existing files. A named path expands to itself even when the file is missing
  /// (`LtxDocumentSource::resolve_include`), so only that one is read to check.
  fn resolve_reached(source: &dyn LtxDocumentSource, directory: &str, statement: &str) -> XrfResult<Vec<String>> {
    let candidates: Vec<String> = source.resolve_include(directory, statement)?;

    if statement.contains(LTX_SYMBOL_INCLUDE_WILDCARD) {
      return Ok(candidates);
    }

    let mut reached: Vec<String> = Vec::new();

    for candidate in candidates {
      match source.read_document(&candidate) {
        Ok(Some(_)) => reached.push(candidate),
        Ok(None) => {}
        // The file exists; its syntax error is reported on that file, not on this include.
        Err(XrfError::Syntax { .. }) => reached.push(candidate),
        Err(error) => return Err(error),
      }
    }

    Ok(reached)
  }
}
