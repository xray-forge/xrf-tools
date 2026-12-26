use xrf_vfs::{XrayAsset, XrayLogicalPath};

/// Level directory of the gamedata, with every file in it.
pub(crate) struct PlannedLevel<'a> {
  /// Directory, such as `levels/jupiter`.
  pub(crate) asset: XrayLogicalPath,
  pub(crate) files: Vec<&'a XrayAsset>,
}
