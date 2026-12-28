use std::sync::Arc;

use xray_shaders::XrayShaderScript;
use xrf_vfs::XrayAsset;

/// Renderer script of a shader name: its file, its logical path and its passes.
pub(crate) struct XraySurfaceScriptFile {
  pub asset: XrayAsset,
  pub logical_path: String,
  pub script: Arc<XrayShaderScript>,
}
