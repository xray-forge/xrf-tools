/// A rendered stretch of a sequence's sound for its video: interleaved stereo at
/// [`crate::viewer::sequence::SequenceSound::RATE`], starting `at` sound frames after the first frame read back, where
/// the video's time starts.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SequenceSoundChunk {
  pub at: u64,
  pub samples: Vec<f32>,
}
