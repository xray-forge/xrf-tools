/// Byte offsets of a node's fields in one `level.ai` version, `NodeCompressed7` to `NodeCompressed13`
/// (`Common/LevelStructure.hpp`).
///
/// A link is a `u32` at its offset, shifted right and masked to its width. The bits past the fourth link hold a light
/// value older compilers wrote and no loader reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LevelAiNodeLayout {
  /// Bytes one node occupies.
  pub size: usize,
  /// Bits one link occupies.
  pub link_bits: u32,
  /// Offset of each link's 32-bit word and the shift into it.
  pub links: [(usize, u32); 4],
  pub high_cover: usize,
  /// Equal to `high_cover` where a version keeps one cover set.
  pub low_cover: usize,
  pub plane: usize,
  pub position: usize,
  /// Whether the packed cell is a whole `u32` (`NodePosition12`) rather than three bytes (`NodePosition4`).
  pub is_wide_position: bool,
}

impl LevelAiNodeLayout {
  const LINKS_23: [(usize, u32); 4] = [(0, 0), (2, 7), (5, 6), (8, 5)];
  const LINKS_25: [(usize, u32); 4] = [(0, 0), (3, 1), (6, 2), (9, 3)];
  const LINKS_26: [(usize, u32); 4] = [(0, 0), (3, 2), (6, 4), (9, 6)];

  /// `NodeCompressed7`: 12 link bytes, one cover, a plane and a 5-byte position.
  pub(crate) const NODE_7: Self = Self {
    size: 21,
    link_bits: 23,
    links: Self::LINKS_23,
    high_cover: 12,
    low_cover: 12,
    plane: 14,
    position: 16,
    is_wide_position: false,
  };

  /// `NodeCompressed10`: 12 link bytes, high and low cover, a plane and a 5-byte position.
  pub(crate) const NODE_10: Self = Self {
    size: 23,
    link_bits: 23,
    links: Self::LINKS_23,
    high_cover: 12,
    low_cover: 14,
    plane: 16,
    position: 18,
    is_wide_position: false,
  };

  /// `NodeCompressed11`: 13 link bytes, high and low cover, a plane and a 5-byte position.
  pub(crate) const NODE_11: Self = Self {
    size: 24,
    link_bits: 25,
    links: Self::LINKS_25,
    high_cover: 13,
    low_cover: 15,
    plane: 17,
    position: 19,
    is_wide_position: false,
  };

  /// `NodeCompressed12`: as [`Self::NODE_11`] with a 6-byte position.
  pub(crate) const NODE_12: Self = Self {
    size: 25,
    link_bits: 25,
    links: Self::LINKS_25,
    high_cover: 13,
    low_cover: 15,
    plane: 17,
    position: 19,
    is_wide_position: true,
  };

  /// `NodeCompressed13`: as [`Self::NODE_12`] with 26-bit links.
  pub(crate) const NODE_13: Self = Self {
    size: 25,
    link_bits: 26,
    links: Self::LINKS_26,
    high_cover: 13,
    low_cover: 15,
    plane: 17,
    position: 19,
    is_wide_position: true,
  };

  /// Returns the bits the link block holds past its four links, where older compilers wrote the light.
  pub(crate) const fn get_light_bits(&self) -> u32 {
    self.high_cover as u32 * 8 - 4 * self.link_bits
  }
}
