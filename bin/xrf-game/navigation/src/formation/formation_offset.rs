use xrf_game_objects::ObjectPlace;
use xrf_math::glam::Vec3;

/// Where a formation slot stands from its commander: a direction in the commander's frame, `+z` ahead and `+x` the side
/// that is engine `+x` while it faces `+z`, and a distance along it. xray16: `xr_patrol` formation `dir` and `dist`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormationOffset {
  /// Direction from the commander in its own frame; its length is not used.
  pub direction: Vec3,
  /// Distance from the commander along the direction, in metres.
  pub distance: f32,
}

impl FormationOffset {
  /// Distance past the slot's own beyond which a follower runs to catch up, in metres (`xr_patrol`).
  pub const CATCH_UP_DISTANCE: f32 = 2.0;

  /// Returns where the slot stands for a commander at `commander`: the direction turned by its heading and set the
  /// distance off its position, level with it. Turned with `libm`, so it is the same on every platform.
  pub fn get_position(&self, commander: &ObjectPlace) -> Vec3 {
    let length: f32 = (self.direction.x * self.direction.x + self.direction.z * self.direction.z).sqrt();

    if length <= 0.0 {
      return commander.position;
    }

    let scale: f32 = self.distance / length;
    let side: f32 = self.direction.x * scale;
    let ahead: f32 = self.direction.z * scale;
    // The heading turns `+z` to face `(-sin, cos)`, as `ObjectPlace::get_facing` reads it back.
    let sin: f32 = libm::sinf(commander.direction.y);
    let cos: f32 = libm::cosf(commander.direction.y);

    Vec3::new(
      commander.position.x + side * cos - ahead * sin,
      commander.position.y,
      commander.position.z + side * sin + ahead * cos,
    )
  }

  /// Returns whether a follower `distance` metres from its commander is far enough behind its slot to run.
  pub fn is_far_behind(&self, distance: f32) -> bool {
    distance > self.distance + Self::CATCH_UP_DISTANCE
  }
}
