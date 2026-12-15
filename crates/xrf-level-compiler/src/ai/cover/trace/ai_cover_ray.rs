/// A corner node's ray once traced: the sector it falls in and how much of it passed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiCoverRay {
  pub(crate) sector: usize,
  pub(crate) transmittance: f32,
}
