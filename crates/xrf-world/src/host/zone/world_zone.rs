use xrf_math::glam::{Mat4, Vec3};

/// One of a level's zones that slows while the camera stands far (`CCustomZone::shedule_Update`), in engine space: how
/// it spawned and the sphere of its shapes (`CCF_Shape::ComputeBounds`) the distance is measured to. A zone always fast
/// (`[fast_mode] always_fast`) never slows and is none of these.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldZone {
  /// The spawned object's id, which its idle light, particles and sounds name it by.
  pub id: u16,
  /// Where it spawned and how it turned (`XFORM()`).
  pub transform: Mat4,
  /// The object motion a torrid zone follows (`motion_name`), which sets its whole transform in place of the spawn's.
  pub motion: Option<String>,
  /// The sphere's centre in the zone's own space (`s.P`), and its radius; the origin and nothing for a zone with no
  /// shapes, as an empty form's sphere is its point.
  pub center: Vec3,
  pub radius: f32,
}

impl WorldZone {
  /// How far `eye` stands outside its sphere, the zone placed by `transform`:
  /// `distance_to(XFORM().transform_tiny(s.P)) - s.R`.
  pub fn get_distance(&self, transform: &Mat4, eye: Vec3) -> f32 {
    eye.distance(transform.transform_point3(self.center)) - self.radius
  }
}
