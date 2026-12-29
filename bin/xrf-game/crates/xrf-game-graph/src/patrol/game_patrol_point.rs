use xrf_math::glam::Vec3;

/// Point of a patrol.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePatrolPoint {
  /// Position in the patrol's level.
  pub position: Vec3,
  /// Name that scripts read what to do there from, such as `wp00|a=guard`; `None` for one that only numbers it.
  pub name: Option<String>,
  /// Bits that pair the point with points of another patrol, such as those to look at from here
  /// (`CPatrolPoint::flags`).
  pub flags: u32,
}
