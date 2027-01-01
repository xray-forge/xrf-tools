use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{RenderGrassModel, StaticVertex};

use crate::scene::level::grass::grass_model_record::GrassModelRecord;

#[test]
fn measures_a_model_for_its_planting() {
  let model: RenderGrassModel = RenderGrassModel {
    min_scale: 0.5,
    max_scale: 2.0,
    vertices: [[-1.0, 0.0, 0.0], [1.0, 2.0, 0.0], [0.0, 1.0, 1.0]]
      .map(|position| StaticVertex {
        position: Vec3::from(position),
        uv: Vec2::ZERO,
      })
      .to_vec(),
    indices: vec![0, 1, 2],
    ..RenderGrassModel::default()
  };
  let record: GrassModelRecord = GrassModelRecord::of(&model, 7, 30);

  // A box of 2 by 2 by 1 metres, whose half diagonal is 1.5.
  assert_eq!(record.shape, Vec4::new(0.5, 2.0, 1.5, 2.0));
  assert_eq!(record.spread, 1.0);
  assert_eq!(record.get_reach(), 7.0);
  assert_eq!((record.index_count, record.first_index), (3, 30));
}

#[test]
fn measures_a_model_without_vertices_as_nothing() {
  let record: GrassModelRecord = GrassModelRecord::of(&RenderGrassModel::default(), 0, 0);

  assert_eq!(record.shape, Vec4::ZERO);
  assert_eq!(record.get_reach(), 0.0);
}
