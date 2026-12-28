use xray_ogf::{
  OgfFile, OgfGeometry, OgfHeaderChunk, OgfTextureChunk, OgfVertex, OgfVertexData, OgfVertexLink, OgfVertexLinks,
};
use xrf_math::{Aabb, Sphere, Vector3d};

/// Creates a square of `size` metres facing the viewer, with a missing texture.
pub(crate) fn board(size: f32) -> OgfFile {
  let vertex = |x: f32, y: f32| OgfVertex {
    position: Vector3d { x, y, z: 0.0 },
    normal: Vector3d { x: 0.0, y: 0.0, z: 1.0 },
    tangent: Vector3d { x: 1.0, y: 0.0, z: 0.0 },
    binormal: Vector3d { x: 0.0, y: 1.0, z: 0.0 },
    texture_u: x / size,
    texture_v: y / size,
    links: OgfVertexLinks::from([OgfVertexLink { bone: 0, weight: 1.0 }]),
  };
  let vertices: Vec<OgfVertex> = vec![
    vertex(0.0, 0.0),
    vertex(size, 0.0),
    vertex(size, size),
    vertex(0.0, size),
  ];

  OgfFile {
    header: OgfHeaderChunk {
      version: 4,
      model_type: 5,
      shader_id: 0,
      bounding_box: Aabb {
        min: Vector3d { x: 0.0, y: 0.0, z: 0.0 },
        max: Vector3d {
          x: size,
          y: size,
          z: 0.0,
        },
      },
      bounding_sphere: Sphere {
        center: Vector3d {
          x: size / 2.0,
          y: size / 2.0,
          z: 0.0,
        },
        radius: size,
      },
    },
    texture: Some(OgfTextureChunk {
      texture_name: String::from("test\\board"),
      shader_name: String::from("models\\model"),
      trailing: Vec::new(),
    }),
    geometry: Some(OgfGeometry {
      vertex_count: Some(vertices.len() as u32),
      // Both sides, so it is visible from any direction.
      indices: Some(vec![0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0]),
      skin_bone_indices: vec![0],
      vertex_format: Some(0x1207_1980),
      vertices: Some(OgfVertexData::Skinned(vertices)),
    }),
    description: None,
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
