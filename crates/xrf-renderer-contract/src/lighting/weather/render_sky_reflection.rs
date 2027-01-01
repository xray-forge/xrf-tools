/// How a surface reflects the sky: the gloss that weighs the reflection, and the direction the sky's cube is read along.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RenderSkyReflection {
  /// The surface's own gloss, in any weather. The reflected direction is lowered, all but one straight up.
  #[default]
  SurfaceGloss,
  /// The rain's gloss: none while it is dry, then the more the less the hemisphere lights the surface. The reflected
  /// direction is projected on the cube's faces, and lowered on all but the top one.
  RainGloss,
}
