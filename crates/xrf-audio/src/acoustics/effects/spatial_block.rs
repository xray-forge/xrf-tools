use crate::acoustics::effects::stereo_buffers::StereoBuffers;

/// One mixer block of a spatial voice through its effects: after the direct path, which the listener's reverb is sent,
/// and at each ear.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SpatialBlock<'a> {
  pub(crate) direct: &'a [f32],
  pub(crate) stereo: StereoBuffers<'a>,
}
