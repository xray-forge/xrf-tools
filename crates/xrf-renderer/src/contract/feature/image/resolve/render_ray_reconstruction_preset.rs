use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

/// Which of DLSS ray reconstruction's models denoises and upscales: NVIDIA's pick, or one for every quality.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderRayReconstructionPreset {
  /// NVIDIA's pick, which a driver update may change; E under linear lighting, whose dark foliage against a bright
  /// sky F breaks into red, green and blue blotches and whose sun glint on water D holds for seconds once it moves.
  #[default]
  Default,
  /// DLSS 4's transformer model, the one games ship.
  D,
  /// A further model of DLSS 4's, which NVIDIA's guides do not describe.
  E,
  /// DLSS 4.5's second-generation transformer model, NVIDIA's pick now.
  F,
}
