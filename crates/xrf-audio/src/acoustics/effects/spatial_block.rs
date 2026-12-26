use crate::acoustics::effects::stereo_buffers::StereoBuffers;

/// Mixer block of a spatial voice after the direct path, which feeds the listener's reverb, and at each ear.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SpatialBlock<'a> {
  pub(crate) direct: &'a [f32],
  pub(crate) stereo: StereoBuffers<'a>,
}
