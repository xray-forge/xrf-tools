/// How rain wets the surfaces near the camera: the patterns of its water, and what the water does to their look.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderWetSurfaces {
  /// `s_water`: a volume of rippling normals, one slice for each moment.
  pub splash: String,
  /// `s_waterFall`: normals of water running down.
  pub flow: String,
  /// Times a second that the splashes run through their volume.
  pub splash_rate: f32,
  /// Repeats of its map a second that water runs down an upright wall, slower the less it stands.
  pub flow_rate: f32,
  /// How far running water bends a surface's normal.
  pub flow_strength: f32,
  /// Height added to the normals of the splashes and of running water, along the world axis each is laid on.
  pub normal_lift: f32,
  /// Depth in metres from the camera at which the wetting has faded out. It starts to fade at 5 m, so this is more.
  ///
  /// Where reflections are traced, only the splashes and running water end here; the rest ends where the traces do.
  pub distance: f32,
  /// Gloss that a fully wet white surface gains.
  pub gloss_gain: f32,
  /// Least share of its colour that a wet surface keeps.
  pub least_albedo: f32,
  /// Share of its colour that every surface gains while the level is fully wet, against the darkening; none where
  /// reflections are traced.
  pub albedo_gain: f32,
}
