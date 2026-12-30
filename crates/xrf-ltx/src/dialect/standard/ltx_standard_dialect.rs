use xrf_error::XrfResult;

use crate::dialect::{
  LtxDialect, LtxIncludeMerger, LtxLateParent, LtxLoadOrder, LtxProvenance, LtxResolution, LtxResolveRequest,
};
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
    let mut ltx: Ltx = LtxIncludeMerger::merge(root, source)?;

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
