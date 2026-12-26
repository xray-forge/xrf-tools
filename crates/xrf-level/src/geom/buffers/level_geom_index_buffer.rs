use serde::{Deserialize, Serialize};

/// Count and place of one index buffer of a level's render geometry, without its indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGeomIndexBuffer {
  pub index_count: u32,
  /// Offset of the indices in the chunk that holds them.
  pub payload_offset: u64,
}

impl LevelGeomIndexBuffer {
  /// Bytes one index occupies; the engine creates the buffer as `iCount * 2`.
  pub const INDEX_SIZE: u64 = 2;

  /// Returns the bytes of indices the buffer holds.
  pub const fn get_payload_size(&self) -> u64 {
    self.index_count as u64 * Self::INDEX_SIZE
  }

  /// Returns the triangle count of the indices, taken as a triangle list.
  pub const fn get_triangles_count(&self) -> u32 {
    self.index_count / 3
  }
}
