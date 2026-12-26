use xrf_error::{XrfError, XrfResult};

use crate::geom::vertex::level_vertex_bytes::LevelVertexBytes;
use crate::geom::vertex::level_vertex_layout::LevelVertexLayout;

/// Stored vertices of one visual with their layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelVertexPayload {
  layout: LevelVertexLayout,
  /// A whole number of strides, so each vertex is read through its layout unchecked.
  bytes: Vec<u8>,
}

impl LevelVertexPayload {
  /// Creates a payload from `bytes`, which must be whole vertices.
  pub(crate) fn new(layout: LevelVertexLayout, bytes: Vec<u8>) -> Self {
    debug_assert!(
      bytes.len().is_multiple_of(layout.get_stride() as usize),
      "a payload holds whole vertices"
    );

    Self { layout, bytes }
  }

  /// Creates a payload from `bytes`, checking that they are whole vertices of `layout`.
  ///
  /// # Errors
  ///
  /// Returns an error when `bytes` are not whole vertices of the layout.
  pub fn of(layout: LevelVertexLayout, bytes: Vec<u8>) -> XrfResult<Self> {
    if !bytes.len().is_multiple_of(layout.get_stride() as usize) {
      return Err(XrfError::invalid(format!(
        "{} bytes are not whole level vertices of stride {}",
        bytes.len(),
        layout.get_stride()
      )));
    }

    Ok(Self::new(layout, bytes))
  }

  /// Returns the layout of the vertices.
  pub const fn get_layout(&self) -> &LevelVertexLayout {
    &self.layout
  }

  /// Returns the vertices' bytes as stored.
  pub fn get_bytes(&self) -> &[u8] {
    &self.bytes
  }

  /// Iterates the vertices, each read through the layout.
  pub fn vertices(&self) -> impl Iterator<Item = LevelVertexBytes<'_>> {
    LevelVertexBytes::each(&self.layout, &self.bytes)
  }

  /// Returns the vertex count.
  pub fn len(&self) -> usize {
    self.bytes.len() / self.layout.get_stride() as usize
  }

  /// Returns whether there are no vertices.
  pub fn is_empty(&self) -> bool {
    self.bytes.is_empty()
  }
}
