use xrf_vfs::{XrayAsset, XrayLogicalPath};

/// A level's directory of the gamedata, with every file in it.
pub(crate) struct PlannedLevel<'a> {
  /// The directory, `levels/<name>`.
  pub(crate) asset: XrayLogicalPath,
  pub(crate) files: Vec<&'a XrayAsset>,
}
