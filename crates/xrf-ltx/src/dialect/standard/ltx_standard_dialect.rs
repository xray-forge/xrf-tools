use xrf_error::{XrfError, XrfResult};

use crate::dialect::{LtxDialect, LtxProvenance, LtxResolution, LtxResolveRequest, LtxTextInterner};
use crate::document::LtxDocument;
use crate::ltx::Ltx;
use crate::source::LtxDocumentSource;

/// Standard LTX: what the vanilla engine loads.
///
/// Includes merge in read order, and inheritance resolves against sections already declared. Section names ignore
/// case, so `[A]` after `[a]` is a refused duplicate. Patch operations are refused, since nothing here evaluates them.
#[derive(Debug, Default)]
pub struct LtxStandardDialect;

impl LtxDialect for LtxStandardDialect {
  fn get_name(&self) -> &'static str {
    "ltx"
  }

  /// Yes, as in the engine's `CInifile` (`xr_ini.cpp`).
  fn is_folding_section_names(&self) -> bool {
    true
  }

  /// Nothing. Standard LTX has no notion of one config patching another, so every config stands on its own.
  fn plan_attachments(&self, _roots: &[String], _source: &dyn LtxDocumentSource) -> XrfResult<Vec<String>> {
    Ok(Vec::new())
  }

  fn resolve(
    &self,
    root: &str,
    source: &dyn LtxDocumentSource,
    request: LtxResolveRequest,
  ) -> XrfResult<LtxResolution> {
    // One interner for the root and every file it includes, so a key name written in fifty of them is stored once.
    // Scoped to the merge: it holds a strong handle to every string it has seen, including text a later file overrides,
    // and nothing after this point creates any.
    let mut ltx: Ltx = Self::merge(root, source, &mut LtxTextInterner::default())?;

    ltx.set_source_paths(root);

    if !request.is_with_provenance() {
      return Ok(LtxResolution::new_plain(ltx.into_inherited()?));
    }

    // Inheritance is the only thing that moves a field between sections here: a named section may be declared in
    // exactly one file, because `merge_sections_from` refuses a second one, so every field a section writes itself
    // comes from that section's own declaring file.
    let (ltx, provenance): (Ltx, LtxProvenance) = ltx.into_inherited_recording()?;

    Ok(LtxResolution {
      diagnostics: Vec::new(),
      ltx,
      provenance,
    })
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

  /// Reads one included config and merges everything it includes; `None` for one the source does not hold. A syntax
  /// error names the config, since the caller knows only the root.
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

  /// Merges what one already-read document includes, in read order.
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
        // An include the VFS does not hold is nothing to merge, which is the tolerance a not-yet-generated config
        // gets. A wildcard that matches nothing is the same case.
        if let Some(nested) = Self::merge_included(&path, source, interner)? {
          merged.merge_sections_from(nested, &path)?;
        }
      }
    }

    Ok(merged)
  }

  /// Merges one document's own sections on top of what it includes, `merged`.
  ///
  /// Includes first and the file's own sections last, which is what lets a config declare root fields beside the
  /// files it pulls in.
  fn merge_own(
    mut merged: Ltx,
    logical_path: &str,
    document: &LtxDocument,
    interner: &mut LtxTextInterner,
  ) -> XrfResult<Ltx> {
    let mut lowered: Ltx = Self::lower_with(document, interner)?;

    // Stamped before the merge, so every section keeps the file whose header declared it. Interned, because one file
    // commonly declares hundreds of sections and they can share the one name.
    lowered.set_section_origins(&interner.intern(logical_path));

    // Only the entry file's opt-out counts, which is what the previous include pass did: an included file's directive
    // is dropped along with the rest of its metadata when its sections are merged.
    merged.skipped_checks = lowered.skipped_checks.clone();

    merged.merge_sections_from(lowered, logical_path)?;

    Ok(merged)
  }
}
