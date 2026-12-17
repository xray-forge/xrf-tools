use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

/// Where how an item's icon is drawn was saved.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavedIconRender {
  /// The section saying it, which the item names.
  pub section: String,
  /// The file that section is in.
  pub path: XrayLogicalPath,
}
