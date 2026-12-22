use crate::alloc::UploadSlice;
use crate::graph::GraphBuffer;

/// Where a uniform's value lies.
#[derive(Clone, Copy, Debug)]
pub(crate) enum UniformSource {
  /// At a slice of the frame's upload ring, which the graph does not track: nothing writes it once it is flushed.
  Upload(UploadSlice),
  /// At the head of a buffer the graph tracks.
  Buffer(GraphBuffer),
}
