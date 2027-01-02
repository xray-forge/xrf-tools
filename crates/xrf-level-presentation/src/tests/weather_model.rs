use xray_level::{DetailModel, DetailVertex};
use xrf_level_source::LevelTextureReference;
use xrf_math::Vector3d;

use crate::weather::render::LevelWeatherModel;

#[test]
fn reads_a_model_into_the_renderers_space_and_winding() {
  let vertex = |x: f32, y: f32, z: f32| DetailVertex {
    position: Vector3d::new(x, y, z),
    u: 0.0,
    v: 1.0,
  };
  let model: LevelWeatherModel = LevelWeatherModel::of(
    &DetailModel {
      shader: String::new(),
      texture: String::from("fx\\fx_rain"),
      flags: 0,
      min_scale: 1.0,
      max_scale: 1.0,
      vertices: vec![vertex(0.0, 1.0, 2.0), vertex(3.0, 4.0, -5.0), vertex(6.0, 7.0, 0.5)],
      indices: vec![0, 1, 2],
    },
    LevelTextureReference {
      reference: String::from("fx\\fx_rain"),
      logical_path: None,
    },
  );

  assert_eq!(model.positions, [0.0, 1.0, -2.0, 3.0, 4.0, 5.0, 6.0, 7.0, -0.5]);
  assert_eq!(model.indices, [0, 2, 1]);
}
