use xrf_math::glam::Vec3;
use xrf_physics::ObstacleId;

use crate::obstacle::obstacle_form::ObstacleForm;

/// An object standing as an obstacle: its form, where its record stood it when its body was last placed, and its body
/// in the physics world; `None` for a visual whose shell gives none or a body the world refused, each said once and
/// tried again only once the object's form or place changes.
#[derive(Clone, Debug, PartialEq)]
pub struct ObstacleEntry {
  pub form: ObstacleForm,
  /// The record's position.
  pub position: Vec3,
  /// A prop's spawn angles as its record holds them; zero for a creature.
  pub direction: Vec3,
  pub obstacle: Option<ObstacleId>,
  /// The sync that last found the object standing, so one no longer standing is swept.
  pub(crate) swept: u64,
}
