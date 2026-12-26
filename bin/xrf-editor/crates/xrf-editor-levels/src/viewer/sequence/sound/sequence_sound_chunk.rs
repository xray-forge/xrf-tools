/// Rendered chunk of a sequence's sound for its video: interleaved stereo at
/// [`crate::viewer::sequence::SequenceSound::RATE`].
///
/// `at` counts sound frames from the first frame read back, where the video starts.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SequenceSoundChunk {
  pub at: u64,
  pub samples: Vec<f32>,
}
