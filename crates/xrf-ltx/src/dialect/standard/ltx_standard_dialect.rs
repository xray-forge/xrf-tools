use xrf_error::{XrfError, XrfResult};

use crate::dialect::{
  LtxDialect, LtxLateParent, LtxLoadOrder, LtxProvenance, LtxResolution, LtxResolveRequest, LtxTextInterner,
};
use crate::document::LtxDocument;
use crate::ltx::Ltx;
use crate::source::LtxDocumentSource;

/// Standard LTX, as the vanilla engine loads it.
///
/// Includes merge in read order, and inheritance resolves once all of them are merged. Section names ignore case, so
/// `[A]` after `[a]` is a refused duplicate. DLTX operations are refused.
#[derive(Debug, Default)]
pub struct LtxStandardDialect;

impl LtxDialect for LtxStandardDialect {
  fn get_name(&self) -> &'static str {
    "ltx"
  }

  /// Returns true, as in the engine's `CInifile` (`xr_ini.cpp`).
  fn is_folding_section_names(&self) -> bool {
    true
  }

  /// Returns nothing, since no standard config patches another.
  fn plan_attachments(&self, _roots: &[String], _source: &dyn LtxDocumentSource) -> XrfResult<Vec<String>> {
    Ok(Vec::new())
  }

  fn resolve(
    &self,
    root: &str,
    source: &dyn LtxDocumentSource,
    request: LtxResolveRequest,
  ) -> XrfResult<LtxResolution> {
    // One interner for the root and its includes. It is dropped after the merge, since it keeps every text it has seen
    // alive, overridden ones included.
    let mut ltx: Ltx = Self::merge(root, source, &mut LtxTextInterner::default())?;

    ltx.set_source_paths(root);

    if !request.is_with_provenance() {
      return Ok(LtxResolution::new_plain(ltx.into_inherited()?));
    }

    // A named section is declared in exactly one file, since `merge_sections_from` refuses a second, so every field a
    // section writes itself comes from that file.
    let (ltx, provenance): (Ltx, LtxProvenance) = ltx.into_inherited_recording()?;

    Ok(LtxResolution {
      diagnostics: Vec::new(),
      ltx,
      provenance,
    })
  }

  fn find_late_parents(&self, root: &str, source: &dyn LtxDocumentSource) -> XrfResult<Vec<LtxLateParent>> {
    LtxLoadOrder::find_late_parents(root, source)
  }
}

impl LtxStandardDialect {
  /// Reads one config and merges everything it includes, depth first and in read order.
  fn merge(logical_path: &str, source: &dyn LtxDocumentSource, interner: &mut LtxTextInterner) -> XrfResult<Ltx> {
    let Some(document) = source.read_document(logical_path)? else {
      return Err(XrfError::invalid(format!(
        "Failed to read ltx file, '{logical_path}' is not in scope"
      )));
    };

    let included: Ltx = Self::merge_includes(logical_path, &document, source, interner)?;

    Self::merge_own(included, logical_path, &document, interner)
  }

  /// Reads one included config with everything it includes, or `None` when the source does not hold it; a syntax error
  /// names the config.
  fn merge_included(
    logical_path: &str,
    source: &dyn LtxDocumentSource,
    interner: &mut LtxTextInterner,
  ) -> XrfResult<Option<Ltx>> {
    let Some(document) = source
      .read_document(logical_path)
      .map_err(|error| error.with_syntax_file(logical_path))?
    else {
      return Ok(None);
    };
    let included: Ltx = Self::merge_includes(logical_path, &document, source, interner)?;

    Self::merge_own(included, logical_path, &document, interner)
      .map(Some)
      .map_err(|error| error.with_syntax_file(logical_path))
  }

  /// Merges the includes of a parsed document, in read order.
  fn merge_includes(
    logical_path: &str,
    document: &LtxDocument,
    source: &dyn LtxDocumentSource,
    interner: &mut LtxTextInterner,
  ) -> XrfResult<Ltx> {
    let directory: &str = Ltx::directory_of(logical_path);
    let mut merged: Ltx = Ltx::new();
    let mut included: Vec<String> = Vec::new();

    for statement in document.list_included() {
      if included.iter().any(|held| held == statement) {
        return Err(XrfError::invalid(format!(
          "Failed to parse include statement in ltx file, including '{statement}' more than once"
        )));
      }

      included.push(String::from(statement));

      for path in source.resolve_include(directory, statement)? {
        // A missing include merges nothing, so a config that is not generated yet is tolerated.
        if let Some(nested) = Self::merge_included(&path, source, interner)? {
          merged.merge_sections_from(nested, &path)?;
        }
      }
    }

    Ok(merged)
  }

  /// Merges a document's own sections into `merged`, after the files it includes.
  fn merge_own(
    mut merged: Ltx,
    logical_path: &str,
    document: &LtxDocument,
    interner: &mut LtxTextInterner,
  ) -> XrfResult<Ltx> {
    let mut lowered: Ltx = Self::lower_with(document, interner)?;

    // Stamped before the merge, so each section keeps the file whose header declared it.
    lowered.set_section_origins(&interner.intern(logical_path));

    // Only the entry file's opt-out counts; an included file's is dropped.
    merged.skipped_checks = lowered.skipped_checks.clone();

    merged.merge_sections_from(lowered, logical_path)?;

    Ok(merged)
  }
}
