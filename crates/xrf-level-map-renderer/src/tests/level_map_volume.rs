use xrf_level_source::LevelMapArea;
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_visual::VisualBounds;

use crate::level::LevelMapVolume;

#[test]
fn turns_the_renderers_box_back_into_engine_space() {
  let bounds: VisualBounds = VisualBounds {
    bounding_box: Aabb {
      min: Vector3d::from([-10.0, -2.0, -30.0]),
      max: Vector3d::from([20.0, 8.0, 5.0]),
    },
    bounding_sphere: Sphere {
      center: Vector3d::from([0.0; 3]),
      radius: 1.0,
    },
  };

  assert_eq!(
    LevelMapVolume::from(&bounds),
    LevelMapVolume {
      area: LevelMapArea {
        min_x: -10.0,
        min_z: -5.0,
        max_x: 20.0,
        max_z: 30.0,
      },
      bottom: -2.0,
      top: 8.0,
    }
  );
}
