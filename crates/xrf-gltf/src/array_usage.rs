use gltf::json::buffer::Target;

/// Contents of an array of the buffer, which decide the view it is in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArrayUsage {
  VertexAttribute,
  Indices,
  InverseBindMatrices,
  /// Times or values of a clip's keys.
  Keys,
}

impl ArrayUsage {
  /// Returns what a renderer binds a view of such arrays as, or `None` when it reads them itself.
  pub(crate) fn get_target(self) -> Option<Target> {
    match self {
      Self::VertexAttribute => Some(Target::ArrayBuffer),
      Self::Indices => Some(Target::ElementArrayBuffer),
      Self::InverseBindMatrices | Self::Keys => None,
    }
  }
}
