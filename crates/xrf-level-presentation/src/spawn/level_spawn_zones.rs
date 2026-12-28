use xray_spawn::{AlifeObject, AlifeObjectCustomZone, AlifeObjectMotion, Shape};
use xrf_level_source::LevelSpawn;
use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Sphere, Vector3d};
use xrf_visual::VisualTransform;
use xrf_world::WorldZone;

/// Selection of the zones that slow while the camera is far.
pub(crate) struct LevelSpawnZones;

impl LevelSpawnZones {
  /// Returns the kept anomalous, visual and torrid zones of `spawn` in spawn order (`CCustomZone::net_Spawn`), without
  /// those whose custom data keeps them always fast.
  pub(crate) fn list(spawn: &LevelSpawn) -> Vec<WorldZone> {
    spawn.list_kept().filter_map(Self::find_zone).collect()
  }

  fn find_zone(object: &AlifeObject) -> Option<WorldZone> {
    let zone: &AlifeObjectCustomZone = object.inherited.get_custom_zone()?;

    if zone.is_always_fast() {
      return None;
    }

    // Bounding sphere of the zone's shapes (`CCF_Shape::ComputeBounds`); a point at the origin without shapes.
    let Sphere { center, radius } = Shape::get_bounding_sphere(&zone.base.shape).unwrap_or(Sphere {
      center: Vector3d::ZERO,
      radius: 0.0,
    });

    Some(WorldZone {
      id: object.header.spawn_id,
      transform: Mat4::from_cols_array(
        &VisualTransform::of_spawn(&object.header.position, &object.header.direction)
          .mirrored()
          .to_matrix(),
      ),
      motion: object
        .inherited
        .get_zone_motion()
        .and_then(AlifeObjectMotion::get_name)
        .map(str::to_owned),
      center: Vec3::new(center.x, center.y, center.z),
      radius,
    })
  }
}
