/// Textures of surfaces wet with rain, as `CBlender_rain` binds them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderWetSurfaces {
  /// `s_water`: a volume of rippling normals, one slice for each moment.
  pub splash: String,
  /// `s_waterFall`: normals of water running down.
  pub flow: String,
}
