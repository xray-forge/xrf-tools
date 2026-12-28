use xray_chunk::ChunkRecord;
use xrf_bytes::LittleEndian;
use xrf_error::XrfResult;

use crate::data::graph::game_vertex_id::GameVertexId;

/// Cell of one AI node, `CGameLevelCrossTable::CCell`: the nearest game vertex and the distance to it in metres along
/// links.
///
/// A node no graph point reaches keeps the level's first vertex and a distance with the bits of `u32::MAX`.
///
/// Packed to two bytes like the engine's and keeping the vertex in the file's 16 bits, so a cell takes 6 bytes in
/// memory instead of 8. Copy the distance out before use: a reference to it would be misaligned.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C, packed(2))]
pub struct GraphCrossTableCell {
  game_vertex_id: u16,
  pub distance: f32,
}

impl GraphCrossTableCell {
  /// Size of one cell, packed to two bytes (`#pragma pack(push,2)`).
  pub const SIZE: usize = 2 + 4;

  /// Creates the cell of a node `distance` metres from vertex `game_vertex_id`.
  ///
  /// # Errors
  ///
  /// Returns an error for a vertex id a cell's 16 bits cannot hold.
  pub fn new(game_vertex_id: GameVertexId, distance: f32) -> XrfResult<Self> {
    Ok(Self {
      game_vertex_id: game_vertex_id.to_stored()?,
      distance,
    })
  }

  /// Returns the id of the nearest game vertex, in the whole graph for a cell of a spawn file.
  #[inline]
  pub fn get_game_vertex_id(&self) -> GameVertexId {
    GameVertexId::of_stored(self.game_vertex_id)
  }
}

// Levels hold millions of cells, so a cell in memory must stay the size of one on disk.
const _: () = assert!(size_of::<GraphCrossTableCell>() == GraphCrossTableCell::SIZE);

/// Layout of a cell: the game vertex, then the distance.
impl ChunkRecord<{ Self::SIZE }> for GraphCrossTableCell {
  #[inline]
  fn decode(bytes: &[u8; Self::SIZE]) -> Self {
    Self {
      game_vertex_id: LittleEndian::read_u16(&bytes[..2]),
      distance: LittleEndian::read_f32(&bytes[2..]),
    }
  }

  #[inline]
  fn encode(&self) -> [u8; Self::SIZE] {
    let mut bytes: [u8; Self::SIZE] = [0; Self::SIZE];

    LittleEndian::write_u16(&mut bytes[..2], self.game_vertex_id);
    LittleEndian::write_f32(&mut bytes[2..], self.distance);

    bytes
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::ChunkRecord;

  use crate::data::graph::game_vertex_id::GameVertexId;
  use crate::data::graph::graph_cross_table_cell::GraphCrossTableCell;

  #[test]
  fn encodes_the_vertex_then_the_distance_packed_to_two() {
    let cell: GraphCrossTableCell =
      GraphCrossTableCell::new(GameVertexId(0x1234), 1.0).expect("a vertex id of 16 bits");

    assert_eq!(cell.get_game_vertex_id(), GameVertexId(0x1234));
    assert_eq!(cell.encode(), [0x34, 0x12, 0x00, 0x00, 0x80, 0x3F]);
    assert_eq!(GraphCrossTableCell::decode(&[0x34, 0x12, 0x00, 0x00, 0x80, 0x3F]), cell);
  }
}
