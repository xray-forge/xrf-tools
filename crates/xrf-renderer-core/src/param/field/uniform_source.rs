use crate::alloc::UploadSlice;
use crate::graph::GraphBuffer;

/// Location of a uniform's value.
#[derive(Clone, Copy, Debug)]
pub(crate) enum UniformSource {
  /// Slice of the frame's upload ring, untracked by the graph because nothing writes it after the flush.
  Upload(UploadSlice),
  /// Start of a buffer the graph tracks.
  Buffer(GraphBuffer),
}
