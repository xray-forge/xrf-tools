use serde::Serialize;

/// Report of `xray-thm set-field`: the changed descriptors, and the number left unchanged or skipped.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ThmSetFieldReport {
  /// Descriptors whose bytes changed, or would change on a dry run, in the order they were read.
  pub changed: Vec<String>,
  pub is_dry_run: bool,
  /// Thumbnails that describe an object, a group, a sound or nothing the SDK reads.
  pub skipped: usize,
  /// Texture descriptors that already held every given value and were not rewritten.
  pub unchanged: usize,
}
