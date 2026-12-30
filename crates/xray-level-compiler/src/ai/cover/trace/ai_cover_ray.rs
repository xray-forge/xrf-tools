/// Traced ray of a corner node.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiCoverRay {
  pub(crate) sector: usize,
  pub(crate) transmittance: f32,
}
