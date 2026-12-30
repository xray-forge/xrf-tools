//! Parts of models built in code.

use xray_ogf::{
  OgfChildrenChunk, OgfFile, OgfGeometry, OgfHeaderChunk, OgfModelType, OgfStaticVertex, OgfTextureChunk,
  OgfTextureCoordinates, OgfVertex, OgfVertexData, OgfVertexLink, OgfVertexLinks,
};
use xrf_math::{Aabb, Sphere, Vector3d};

/// Creates a part with a header, a texture and a shader, and the given geometry.
pub(super) fn part(model_type: OgfModelType, geometry: Option<OgfGeometry>) -> OgfFile {
  OgfFile {
    header: OgfHeaderChunk {
      version: 4,
      model_type: model_type as u8,
      shader_id: 0,
      bounding_box: Aabb::of_point(&Vector3d::ZERO),
      bounding_sphere: Sphere {
        center: Vector3d::ZERO,
        radius: 0.0,
      },
    },
    texture: Some(OgfTextureChunk {
      texture_name: String::from("act\\act_coat"),
      shader_name: String::from("models\\model"),
      trailing: Vec::new(),
    }),
    description: None,
    geometry,
    geometry_container: None,
    fastpath: None,
    swi_data: None,
    swi_container: None,
    children: None,
    children_links: None,
    tree_definition: None,
    lod_definition: None,
    bones: None,
    kinematics: None,
    ik_data: None,
    user_data: None,
    lods: None,
    motions: None,
    collision_vertices: None,
    collision_indices: None,
    residue: None,
  }
}

/// Creates a model of the given parts.
pub(super) fn model(parts: Vec<OgfFile>) -> OgfFile {
  OgfFile {
    children: Some(OgfChildrenChunk { nested: parts }),
    ..part(OgfModelType::SkeletonAnim, None)
  }
}

/// Creates the geometry of one triangle over `vertices`.
pub(super) fn geometry(vertices: OgfVertexData) -> OgfGeometry {
  OgfGeometry {
    vertex_count: Some(vertices.len() as u32),
    indices: Some(vec![0, 1, 2]),
    skin_bone_indices: Vec::new(),
    vertex_format: Some(0x112),
    vertices: Some(vertices),
  }
}

/// Creates a vertex whose every value differs, bound to `links`.
pub(super) fn skinned_vertex(links: &[OgfVertexLink]) -> OgfVertex {
  OgfVertex {
    position: Vector3d::new(1.0, 2.0, 3.0),
    normal: Vector3d::Z,
    tangent: Vector3d::X,
    binormal: Vector3d::Y,
    texture_u: 0.25,
    texture_v: 0.75,
    links: OgfVertexLinks::from_slice(links),
  }
}

/// Creates a rigid vertex with two sets of texture coordinates.
pub(super) fn static_vertex() -> OgfStaticVertex {
  OgfStaticVertex {
    position: Vector3d::new(1.0, 2.0, 3.0),
    normal: Some(Vector3d::Z),
    point_size: None,
    diffuse: None,
    specular: None,
    texture_coordinates: OgfTextureCoordinates::from_sets(&[&[0.25, 0.75], &[0.5, 0.5]]),
  }
}
