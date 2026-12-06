use xrf_game_objects::ObjectId;

/// How far a step's recoil turned a holder's view, which presentation turns the player's control rotation by, as
/// `CActor::update_camera` turns the active camera: radians of pitch, positive lowering the view, and of yaw, positive
/// turning from `+z` toward `+x`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewKick {
  pub owner: ObjectId,
  pub pitch: f32,
  pub yaw: f32,
}
