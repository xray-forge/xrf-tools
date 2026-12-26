/// Result of a loudness update: whether the emitter is loud enough for a voice, and its priority for one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EmitterCulling {
  pub(crate) is_audible: bool,
  pub(crate) priority: f32,
}
