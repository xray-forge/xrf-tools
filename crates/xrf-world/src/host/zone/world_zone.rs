use xray_spawn::SpawnId;
use xrf_math::glam::{Mat4, Vec3};

/// Zone of a level that slows down far from the camera (`CCustomZone::shedule_Update`), in engine space.
///
/// The distance is measured to the bounding sphere of its shapes (`CCF_Shape::ComputeBounds`). A zone with
/// `[fast_mode] always_fast` never slows down and is not listed.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldZone {
  /// Spawn id, used by its idle light, particles and sounds.
  pub id: SpawnId,
  /// Spawn transform (`XFORM()`).
  pub transform: Mat4,
  /// Object motion a torrid zone follows (`motion_name`), which replaces the whole spawn transform.
  pub motion: Option<String>,
  /// Centre (`s.P`, in the zone's own space) and radius of the sphere; the origin and zero for a zone without shapes.
  pub center: Vec3,
  pub radius: f32,
}

impl WorldZone {
  /// Returns the distance from `eye` to the sphere's surface with the zone at `transform`:
  /// `distance_to(XFORM().transform_tiny(s.P)) - s.R`.
  pub fn get_distance(&self, transform: &Mat4, eye: Vec3) -> f32 {
    eye.distance(transform.transform_point3(self.center)) - self.radius
  }
}
