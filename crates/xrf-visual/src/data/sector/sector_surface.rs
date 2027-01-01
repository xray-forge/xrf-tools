use serde::Serialize;

/// Surface of one part of a sector, from the level's shader table.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorSurface {
  /// Index of the entry in the level's shader table.
  pub shader_id: u16,
  /// Engine shader of the entry; absent when the level has no table.
  pub shader_name: Option<String>,
  /// Base texture of the entry; absent when the level has no table.
  pub texture_name: Option<String>,
  /// Texture that the deferred renderer binds as `s_hemi`, holding hemisphere and sun occlusion.
  pub hemi: Option<String>,
  /// Lightmap of the baked light, which a surface blended over the lit scene is lit by.
  pub lightmap: Option<String>,
}
