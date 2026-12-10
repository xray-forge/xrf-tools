use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

/// Whether the sun's light is shadowed by what the frame's depth shows standing between a surface and the sun.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderContactShadowMode {
  /// The engine's own: the sun's cascades alone.
  #[default]
  CascadesOnly,
  /// Contact shadows: each pixel's ray towards the sun marched over the frame's depth, under the cascades.
  ScreenSpace,
}
