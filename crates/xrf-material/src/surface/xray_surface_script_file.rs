use std::sync::Arc;

use xrf_shaders::XrayShaderScript;
use xrf_vfs::XrayAsset;

/// A renderer script one shader name resolved to: where it was found, the logical path it was looked up by, and its
/// passes.
pub(crate) struct XraySurfaceScriptFile {
  pub asset: XrayAsset,
  pub logical_path: String,
  pub script: Arc<XrayShaderScript>,
}
