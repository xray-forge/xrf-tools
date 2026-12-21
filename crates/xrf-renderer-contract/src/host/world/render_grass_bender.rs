use xrf_math::glam::Vec3;

/// What bends the grass about it this frame, as one of the extended engine's grass benders holds it
/// (`IGame_Persistent`'s `grass_shader_data`), in renderer space. A frame bends by [`Self::LIMIT`] at most besides the
/// camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderGrassBender {
  pub position: Vec3,
  /// The way it pushes, a tuft bent only where it stands that way from it; none pushes every way.
  pub direction: Option<Vec3>,
  /// Metres it bends to and over which its bend fades with height; none for the grass settings' radius over two
  /// metres of height, as a creature's bender takes them.
  pub reach: Option<f32>,
  /// How hard it bends, nought to one, before the grass settings' strengths.
  pub strength: f32,
}

impl RenderGrassBender {
  /// The most benders a frame bends the grass by besides the camera: Screen Space Shaders' sixteen slots less the
  /// player's. Those past it bend nothing.
  pub const LIMIT: usize = 15;
}
