use crate::mount::XrayMountId;
use crate::source::XrayAssetSource;

/// Mount with a new source of what its directory holds now.
#[derive(Debug)]
pub(crate) struct XrayWalkedMount {
  pub(crate) mount: XrayMountId,
  pub(crate) source: Box<dyn XrayAssetSource>,
}
