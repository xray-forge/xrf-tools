use xrf_game_objects::ObjectPlace;
use xrf_math::glam::Vec3;
use xrf_math::libm;

/// Place of a formation slot relative to its commander, as X-Ray's `xr_patrol` gives it by `dir` and `dist`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormationOffset {
  /// Direction from the commander in its own frame: `+z` ahead, and `+x` the engine's `+x` while it faces `+z`. Its
  /// length is ignored.
  pub direction: Vec3,
  /// Distance from the commander along the direction, in metres.
  pub distance: f32,
}

impl FormationOffset {
  /// Metres past the slot's own distance beyond which a follower runs to catch up (`xr_patrol`).
  pub const CATCH_UP_DISTANCE: f32 = 2.0;

  /// Returns the position of the slot for a commander at `commander`, level with it.
  ///
  /// It is turned with `libm`, so it is the same on every platform.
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
