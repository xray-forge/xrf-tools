use xrf_math::glam::Vec3;

/// Object that bends the grass around it this frame, in renderer space.
///
/// It matches one of the extended engine's grass benders (`grass_shader_data` in `IGame_Persistent`). A frame uses at
/// most [`Self::LIMIT`] besides the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderGrassBender {
  pub position: Vec3,
  /// Direction of the push, which bends only grass on that side, or `None` to push in every direction.
  pub direction: Option<Vec3>,
  /// Bending radius in metres, also the height over which the bend fades.
  ///
  /// `None` uses the grass settings' radius and a height of two metres, as for a creature.
  pub reach: Option<f32>,
  /// Strength from 0 to 1, multiplied by the grass settings' strengths.
  pub strength: f32,
}

impl RenderGrassBender {
  /// Most benders of a frame besides the camera; further ones are ignored.
  ///
  /// It is the sixteen slots of Screen Space Shaders less the player's.
  pub const LIMIT: usize = 15;
}
