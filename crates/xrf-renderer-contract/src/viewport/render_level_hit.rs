use serde::{Deserialize, Serialize};

/// Object drawn under a point of a viewport.
///
/// `point` is where the ray from the eye met it, in renderer space, and `depth` is its distance ahead of the camera
/// along the view in metres.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum RenderLevelHit {
  /// Surface compiled into the level.
  Surface {
    sector: u32,
    /// Shader table entry that draws the surface.
    shader_id: u32,
    /// Instanced mesh of the sector, or `None` for its baked geometry.
    mesh: Option<u32>,
    /// Instance of that mesh, or `None` for baked geometry.
    place: Option<u32>,
    /// Whether it is a clump of trees drawn as an impostor.
    is_impostor: bool,
    point: [f32; 3],
    depth: f32,
  },
  /// Object placed by the level's spawn.
  Spawn {
    /// Index among the level's spawned objects.
    object: u32,
    point: [f32; 3],
    depth: f32,
  },
  /// Helper of a level object, hit within a few pixels of its wire even behind other surfaces.
  Helper {
    /// Id that the helper carries.
    object: u32,
    point: [f32; 3],
    depth: f32,
  },
}
