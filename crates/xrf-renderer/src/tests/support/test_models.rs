use xrf_material::{Material, StandardMaterial};
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{StaticMeshCluster, StaticModel, StaticModelPart, VertexLayout};

/// Returns a model of one triangle a part, each part of a material of its own.
pub(crate) fn create_model(parts: usize) -> StaticModel {
  StaticModel {
    words: vec![0; VertexLayout::STRIDE as usize * 3],
    indices: vec![0, 1, 2],
    parts: (0..parts)
      .map(|index| StaticModelPart {
        indices: 0..3,
        clusters: vec![StaticMeshCluster {
          first_index: 0,
          triangles: 1,
          sphere: Vec4::new(0.0, 0.0, 0.0, 1.0),
        }],
        color_id: 0,
        material: Material::Standard(StandardMaterial {
          base_color_texture: Some(format!("part_{index}")),
          ..StandardMaterial::DEFAULT
        }),
      })
      .collect(),
    sphere: Vec4::new(0.0, 0.0, 0.0, 1.0),
    bounds: [Vec3::splat(-1.0), Vec3::ONE],
    skin: None,
  }
}
