use serde::Serialize;

/// Outcome of patching an ogf file's references.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OgfRefsPatchReport {
  /// Bytes of the source file.
  pub original_size: usize,
  /// Bytes of the patched visual.
  pub patched_size: usize,
  /// Number of texture references renamed, or 1 for a rewritten motion refs chunk.
  pub patched_count: u32,
  /// Bytes of the source the engine never reads, discarded by the patch.
  pub discarded_size: usize,
  /// Whether the patched bytes were only checked and not written to the destination.
  pub is_dry_run: bool,
  /// References the source held before the patch.
  pub previous_refs: Vec<String>,
}
