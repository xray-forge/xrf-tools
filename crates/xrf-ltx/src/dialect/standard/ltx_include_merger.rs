use xrf_error::{XrfError, XrfResult};

use crate::dialect::{LtxStandardDialect, LtxTextInterner};
use crate::document::LtxDocument;
use crate::ltx::Ltx;
use crate::source::{LtxDocumentSource, LtxIncludeChain};

/// Merge of a root and everything it includes, depth first and in read order.
pub(crate) struct LtxIncludeMerger<'a> {
  source: &'a dyn LtxDocumentSource,
  chain: LtxIncludeChain,
  /// Interner of the root and its includes, dropped after the merge, since it keeps every text it has seen alive,
  /// overridden ones included.
  interner: LtxTextInterner,
}

impl<'a> LtxIncludeMerger<'a> {
  /// Returns the merged config, whose sections still name their parents.
  ///
  /// # Errors
  ///
  /// Returns an error when the root is not in scope, a config cannot be read or merged, or includes form a loop.
  pub(crate) fn merge(root: &str, source: &'a dyn LtxDocumentSource) -> XrfResult<Ltx> {
    let Some(document) = source.read_document(root)? else {
      return Err(XrfError::invalid(format!(
        "Failed to read ltx file, '{root}' is not in scope"
      )));
    };

    let mut merger: Self = Self {
      source,
      chain: LtxIncludeChain::default(),
      interner: LtxTextInterner::default(),
    };
    let included: Ltx = merger.merge_includes(root, &document)?;

    merger.merge_own(included, root, &document)
  }

  /// Reads one included config with everything it includes, or `None` when the source does not hold it; a syntax error
  /// names the config.
  fn merge_included(&mut self, logical_path: &str) -> XrfResult<Option<Ltx>> {
    let Some(document) = self
      .source
      .read_document(logical_path)
      .map_err(|error| error.with_syntax_file(logical_path))?
    else {
      return Ok(None);
    };
    let included: Ltx = self.merge_includes(logical_path, &document)?;

    self
      .merge_own(included, logical_path, &document)
      .map(Some)
      .map_err(|error| error.with_syntax_file(logical_path))
  }

  /// Merges the includes of a parsed document, in read order.
  fn merge_includes(&mut self, logical_path: &str, document: &LtxDocument) -> XrfResult<Ltx> {
    let directory: &str = Ltx::directory_of(logical_path);
    let mut merged: Ltx = Ltx::new();
    let mut included: Vec<&str> = Vec::new();

    self.chain.enter(logical_path)?;

    for statement in document.list_included() {
      if included.contains(&statement) {
        return Err(XrfError::invalid(format!(
          "Failed to parse include statement in ltx file, including '{statement}' more than once"
        )));
      }

      included.push(statement);

      for path in self.source.resolve_include(directory, statement)? {
        // A missing include merges nothing, so a config that is not generated yet is tolerated.
        if let Some(nested) = self.merge_included(&path)? {
          merged.merge_sections_from(nested, &path)?;
        }
      }
    }

    self.chain.leave();

    Ok(merged)
  }

  /// Merges a document's own sections into `merged`, after the files it includes.
  fn merge_own(&mut self, mut merged: Ltx, logical_path: &str, document: &LtxDocument) -> XrfResult<Ltx> {
    let mut lowered: Ltx = LtxStandardDialect::lower_with(document, &mut self.interner)?;

    // Stamped before the merge, so each section keeps the file whose header declared it.
    lowered.set_section_origins(&self.interner.intern(logical_path));

    // Only the entry file's opt-out counts; an included file's is dropped.
    merged.skipped_checks = lowered.skipped_checks.clone();

    merged.merge_sections_from(lowered, logical_path)?;

    Ok(merged)
  }
}
