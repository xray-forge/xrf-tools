use xray_editable_object::EditableSurface;

/// Mesh layout of the SDK for the kind of object an OGF was exported from.
///
/// A skeleton's single mesh is `skin`, with UV maps named `texture` and a weight map per bone. A static object's mesh
/// is named after the object and has no weight map. Its UV maps are named `Texture`, as in a surface's vertex map
/// field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MeshKind<'a> {
  /// Mesh of a skeleton, its points weighed to these bones by index.
  Skinned {
    bone_names: &'a [String],
  },
  Static,
}

impl<'a> MeshKind<'a> {
  /// Name of a skinned object's mesh in the SDK.
  const SKINNED_MESH_NAME: &'static str = "skin";

  /// Name of a static object's mesh, taken by the SDK from the object and not kept in the OGF.
  const STATIC_MESH_NAME: &'static str = "mesh";

  /// Name of a skinned mesh's UV maps.
  const SKINNED_UV_MAP_NAME: &'static str = "texture";

  pub(crate) fn get_mesh_name(self) -> &'static str {
    match self {
      Self::Skinned { .. } => Self::SKINNED_MESH_NAME,
      Self::Static => Self::STATIC_MESH_NAME,
    }
  }

  pub(crate) fn get_uv_map_name(self) -> &'static str {
    match self {
      Self::Skinned { .. } => Self::SKINNED_UV_MAP_NAME,
      Self::Static => EditableSurface::UV_MAP_NAME,
    }
  }

  /// Returns the bones a point can be weighed to, none for a static mesh.
  pub(crate) fn get_bone_names(self) -> &'a [String] {
    match self {
      Self::Skinned { bone_names } => bone_names,
      Self::Static => &[],
    }
  }
}
