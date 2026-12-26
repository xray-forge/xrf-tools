use xrf_error::XrfResult;
use xrf_ltx::{LtxDocumentSource, LtxResolution, Section};

use crate::resolved::{
  LtxResolvedDiagnostic, LtxResolvedField, LtxResolvedIndex, LtxResolvedIndexEntry, LtxResolvedSection,
};
use crate::structure::LtxDeclaredParents;

/// Reads a resolution as an index and as section bodies, for [`crate::LtxRootReader`].
pub(crate) struct LtxResolvedReader {}

impl LtxResolvedReader {
  /// Returns an index of every section the resolution holds.
  pub(crate) fn read_index(
    entry: &str,
    dialect: &str,
    resolution: &LtxResolution,
    source: &dyn LtxDocumentSource,
    declared: &mut LtxDeclaredParents,
  ) -> XrfResult<LtxResolvedIndex> {
    let mut sections: Vec<LtxResolvedIndexEntry> = Vec::with_capacity(resolution.ltx.len());

    for (name, section) in &resolution.ltx {
      sections.push(LtxResolvedIndexEntry {
        field_count: section.len(),
        origin: section.get_origin().map(String::from),
        parents: Self::read_parents(source, declared, name, section)?,
        name: String::from(name),
      });
    }

    Ok(LtxResolvedIndex {
      dialect: String::from(dialect),
      diagnostics: resolution.diagnostics.iter().map(LtxResolvedDiagnostic::from).collect(),
      entry: String::from(entry),
      sections,
    })
  }

  /// Returns the named sections in the order asked, skipping names the resolution does not hold.
  pub(crate) fn read_sections(
    entry: &str,
    resolution: &LtxResolution,
    source: &dyn LtxDocumentSource,
    declared: &mut LtxDeclaredParents,
    names: &[&str],
  ) -> XrfResult<Vec<LtxResolvedSection>> {
    let mut sections: Vec<LtxResolvedSection> = Vec::with_capacity(names.len());

    for name in names {
      let Some(section) = resolution.ltx.section(name) else {
        continue;
      };

      sections.push(LtxResolvedSection {
        entry: String::from(entry),
        fields: Self::read_fields(resolution, name, section),
        origin: section.get_origin().map(String::from),
        parents: Self::read_parents(source, declared, name, section)?,
        name: String::from(*name),
      });
    }

    Ok(sections)
  }

  /// Returns a section's fields with their recorded origins.
  fn read_fields(resolution: &LtxResolution, name: &str, section: &Section) -> Vec<LtxResolvedField> {
    section
      .iter()
      .map(|(key, value)| LtxResolvedField {
        origin: resolution.get_origin(name, key).into(),
        key: String::from(key),
        value: String::from(value),
      })
      .collect()
  }

  /// Returns the parents a section's header declared, or none when no declaring config is recorded.
  fn read_parents(
    source: &dyn LtxDocumentSource,
    declared: &mut LtxDeclaredParents,
    name: &str,
    section: &Section,
  ) -> XrfResult<Vec<String>> {
    match section.get_origin() {
      Some(origin) => declared.of(source, origin, name),
      None => Ok(Vec::new()),
    }
  }
}
