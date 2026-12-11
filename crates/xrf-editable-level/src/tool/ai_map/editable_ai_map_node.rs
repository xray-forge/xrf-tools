use xrf_chunk::{ChunkRecord, XrayBytes};
use xrf_error::{XrfError, XrfResult};
use xrf_math::AiNodePosition;

/// One node of the AI map tool, `SAINode` as `SAINode::SaveStream` writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditableAiMapNode {
  /// The neighbours across each edge, by node index, [`Self::NO_LINK`] for none.
  pub links: [u32; 4],
  /// The plane normal, compressed (`pvCompress`).
  pub plane: u16,
  /// The cell, and the height across the tool's box.
  pub position: AiNodePosition,
  /// `SAINode`'s flags: selected and the like.
  pub flags: u8,
}

impl EditableAiMapNode {
  /// `InvalidNode` as the three bytes a link is stored in.
  pub const NO_LINK: u32 = 0x00FF_FFFF;

  /// Bytes a node occupies: four three-byte links, the plane, the position and the flags.
  pub const SERIALIZED_SIZE: u64 = 4 * 3 + 2 + 6 + 1;

  /// Refuses a link of `nodes` its three bytes cannot hold, before any is written.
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

/// A node as `SAINode::SaveStream` lays it out: the links, the plane, the position and the flags. Each link is cut to
/// its three bytes, which [`EditableAiMapNode::ensure_links_fit`] checks first.
impl ChunkRecord<{ Self::SERIALIZED_SIZE as usize }> for EditableAiMapNode {
  fn decode(bytes: &[u8; Self::SERIALIZED_SIZE as usize]) -> Self {
    Self {
      links: [0, 3, 6, 9].map(|at| XrayBytes::read_u24(&bytes[at..at + 3])),
      plane: XrayBytes::read_u16(&bytes[12..14]),
      position: AiNodePosition {
        x: XrayBytes::read_u16(&bytes[14..16]).cast_signed(),
        y: XrayBytes::read_u16(&bytes[16..18]),
        z: XrayBytes::read_u16(&bytes[18..20]).cast_signed(),
      },
      flags: bytes[20],
    }
  }

  fn encode(&self) -> [u8; Self::SERIALIZED_SIZE as usize] {
    let mut bytes: [u8; Self::SERIALIZED_SIZE as usize] = [0; Self::SERIALIZED_SIZE as usize];

    for (link, at) in self.links.iter().zip([0, 3, 6, 9]) {
      XrayBytes::write_u24(&mut bytes[at..at + 3], *link);
    }

    XrayBytes::write_u16(&mut bytes[12..14], self.plane);
    XrayBytes::write_u16(&mut bytes[14..16], self.position.x.cast_unsigned());
    XrayBytes::write_u16(&mut bytes[16..18], self.position.y);
    XrayBytes::write_u16(&mut bytes[18..20], self.position.z.cast_unsigned());
    bytes[20] = self.flags;

    bytes
  }
}
