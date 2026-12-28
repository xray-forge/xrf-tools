use serde::Serialize;
use xray_ogf::OgfResidue;

/// Departure of a visual from a well-formed chunk tree that the engine's loader ignores.
///
/// It is either bytes the loader never reads, or a size its payload contradicts, which counts no ignored bytes.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OgfResidueReport {
  cause: String,
  /// Motion reference path completed by the residue, for a split reference only.
  discarded_reference: Option<String>,
  position: u64,
  /// Number of ignored bytes, inside the motion refs chunk and after it.
  size: usize,
}

impl OgfResidueReport {
  /// Creates the report, with `trailing` as the number of ignored bytes inside the motion refs chunk.
  pub(crate) fn new(residue: &OgfResidue, trailing: usize) -> Self {
    Self {
      cause: String::from(residue.cause.as_str()),
      discarded_reference: residue.cause.get_discarded_path().map(String::from),
      position: residue.position,
      size: residue.bytes.len() + trailing,
    }
  }
}
