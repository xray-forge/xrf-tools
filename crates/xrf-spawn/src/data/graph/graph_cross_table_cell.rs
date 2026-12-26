use xrf_chunk::{ChunkRecord, XrayBytes};

/// Cell of one AI node, `CGameLevelCrossTable::CCell`: the nearest game vertex and the distance to it in metres along
/// links.
///
/// A node no graph point reaches keeps the level's first vertex and a distance with the bits of `u32::MAX`.
///
/// Packed to two bytes like the engine's, so a cell takes 6 bytes in memory instead of 8. Copy a field out before use:
/// a reference to the distance would be misaligned.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C, packed(2))]
pub struct GraphCrossTableCell {
  /// Game vertex id in the whole game graph.
  pub game_vertex_id: u16,
  pub distance: f32,
}

impl GraphCrossTableCell {
  /// Size of one cell, packed to two bytes (`#pragma pack(push,2)`).
  pub const SIZE: usize = 2 + 4;
}

// Levels hold millions of cells, so a cell in memory must stay the size of one on disk.
const _: () = assert!(size_of::<GraphCrossTableCell>() == GraphCrossTableCell::SIZE);

/// Layout of a cell: the game vertex, then the distance.
impl ChunkRecord<{ Self::SIZE }> for GraphCrossTableCell {
  #[inline]
  fn decode(bytes: &[u8; Self::SIZE]) -> Self {
    Self {
      game_vertex_id: XrayBytes::read_u16(&bytes[..2]),
      distance: XrayBytes::read_f32(&bytes[2..]),
    }
  }

  #[inline]
  fn encode(&self) -> [u8; Self::SIZE] {
    let mut bytes: [u8; Self::SIZE] = [0; Self::SIZE];

    XrayBytes::write_u16(&mut bytes[..2], self.game_vertex_id);
    XrayBytes::write_f32(&mut bytes[2..], self.distance);

    bytes
  }
}

#[cfg(test)]
mod tests {
  use xrf_chunk::ChunkRecord;

  use crate::data::graph::graph_cross_table_cell::GraphCrossTableCell;

  #[test]
  fn encodes_the_vertex_then_the_distance_packed_to_two() {
    let cell: GraphCrossTableCell = GraphCrossTableCell {
      game_vertex_id: 0x1234,
      distance: 1.0,
    };

    assert_eq!(cell.encode(), [0x34, 0x12, 0x00, 0x00, 0x80, 0x3F]);
    assert_eq!(GraphCrossTableCell::decode(&[0x34, 0x12, 0x00, 0x00, 0x80, 0x3F]), cell);
  }
}
