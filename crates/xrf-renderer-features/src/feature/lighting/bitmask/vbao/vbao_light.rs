/// Indirect light the occlusion's search gathers beside it; the default gathers none.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct VbaoLight {
  /// Strength of the light; zero gathers none.
  pub intensity: f32,
  /// Gathering radius in metres, at least the occlusion's radius.
  pub radius: f32,
  /// Steps taken past the occlusion's.
  pub steps: u32,
}
