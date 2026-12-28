use xrf_bytes::LittleEndian;
use xrf_chunk::ChunkRecord;
use xrf_error::{XrfError, XrfResult};
use xrf_math::AiNodePosition;

/// Node of the AI map tool, `SAINode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditableAiMapNode {
  /// Indices of the neighbours across each edge, [`Self::NO_LINK`] for none.
  pub links: [u32; 4],
  /// Compressed plane normal (`pvCompress`).
  pub plane: u16,
  /// Cell, and height across the tool's box.
  pub position: AiNodePosition,
  /// Editor flags, such as selected.
  pub flags: u8,
}

impl EditableAiMapNode {
  /// `InvalidNode` in the three bytes of a link.
  pub const NO_LINK: u32 = 0x00FF_FFFF;

  /// Size of a node in bytes: four three-byte links, the plane, the position and the flags.
  pub const SERIALIZED_SIZE: u64 = 4 * 3 + 2 + 6 + 1;

  /// Checks that every link of `nodes` fits its three bytes.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first link past [`Self::NO_LINK`].
  pub(crate) fn ensure_links_fit(nodes: &[Self]) -> XrfResult {
    match nodes
      .iter()
      .flat_map(|node| node.links)
      .find(|link| *link > Self::NO_LINK)
    {
      Some(link) => Err(XrfError::invalid(format!(
        "AI map link {link} does not fit the three bytes the tool gives it"
      ))),
      None => Ok(()),
    }
  }
}

/// Layout of `SAINode::SaveStream`: the links, the plane, the position and the flags. A write cuts each link to three
/// bytes, so run `EditableAiMapNode::ensure_links_fit` first.
impl ChunkRecord<{ Self::SERIALIZED_SIZE as usize }> for EditableAiMapNode {
  fn decode(bytes: &[u8; Self::SERIALIZED_SIZE as usize]) -> Self {
    Self {
      links: [0, 3, 6, 9].map(|at| LittleEndian::read_u24(&bytes[at..at + 3])),
      plane: LittleEndian::read_u16(&bytes[12..14]),
      position: AiNodePosition {
        x: LittleEndian::read_u16(&bytes[14..16]).cast_signed(),
        y: LittleEndian::read_u16(&bytes[16..18]),
        z: LittleEndian::read_u16(&bytes[18..20]).cast_signed(),
      },
      flags: bytes[20],
    }
  }

  fn encode(&self) -> [u8; Self::SERIALIZED_SIZE as usize] {
    let mut bytes: [u8; Self::SERIALIZED_SIZE as usize] = [0; Self::SERIALIZED_SIZE as usize];

    for (link, at) in self.links.iter().zip([0, 3, 6, 9]) {
      LittleEndian::write_u24(&mut bytes[at..at + 3], *link);
    }

    LittleEndian::write_u16(&mut bytes[12..14], self.plane);
    LittleEndian::write_u16(&mut bytes[14..16], self.position.x.cast_unsigned());
    LittleEndian::write_u16(&mut bytes[16..18], self.position.y);
    LittleEndian::write_u16(&mut bytes[18..20], self.position.z.cast_unsigned());
    bytes[20] = self.flags;

    bytes
  }
}
