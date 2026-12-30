use serde::Serialize;
use xray_thm::ThmBumpMode;

/// Report of `xray-thm patch-bump`: the previous bump declaration, and the file's size before and after.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ThmPatchBumpReport {
  pub original_size: usize,
  /// Size of the patched file, which a dry run does not write.
  pub patched_size: usize,
  pub previous_name: String,
  /// Previous bump mode, serialized as the number the file stores.
  pub previous_mode: ThmBumpMode,
  pub is_dry_run: bool,
}
