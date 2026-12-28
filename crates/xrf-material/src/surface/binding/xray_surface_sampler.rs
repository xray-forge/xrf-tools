use serde::Serialize;
use xray_shaders::XrayShaderPass;

/// Texture a surface's script binds to a sampler.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XraySurfaceSampler {
  /// Script function whose pass binds it: `normal` for the surface itself, `l_special` for its distortion.
  pub element: String,
  /// Name of the sampler in the shader, such as `s_nmap`.
  pub name: String,
  /// Engine path of the texture, without extension.
  pub texture: String,
}

impl XraySurfaceSampler {
  /// Element that draws the surface itself.
  pub const BASE_ELEMENT: &'static str = XrayShaderPass::BASE_FUNCTION;

  /// Element that draws into the distortion target.
  pub const DISTORTION_ELEMENT: &'static str = XrayShaderPass::SPECIAL_FUNCTION;
}
