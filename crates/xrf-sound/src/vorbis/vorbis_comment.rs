use xrf_bytes::FormatWidth;

use crate::vorbis::vorbis_packet_reader::VorbisPacketReader;

/// Comment header packet, checked as libvorbis's `_vorbis_unpack_comment` checks it. The last field holds the bytes
/// after the comments, which start with the framing bit.
pub(crate) struct VorbisComment {
  vendor: Vec<u8>,
  pub(crate) comments: Vec<Vec<u8>>,
  tail: Vec<u8>,
}

impl VorbisComment {
  pub(crate) const MAGIC: &'static [u8] = b"\x03vorbis";

  pub(crate) fn read(packet: &[u8]) -> Result<Self, String> {
    if !packet.starts_with(Self::MAGIC) {
      return Err(String::from("Ogg stream does not contain a Vorbis comment packet"));
    }

    let mut reader: VorbisPacketReader<'_> = VorbisPacketReader::new(&packet[Self::MAGIC.len()..]);
    let vendor_length: usize = reader.read_length("vendor length")?;
    let vendor: Vec<u8> = reader.read_bytes(vendor_length, "vendor string")?.to_vec();
    let comments_count: u32 = reader.read_u32("comments count")?;

    // Each comment declares its length in four bytes, so a count above a quarter of the remaining bytes is invalid.
    if comments_count as usize > reader.get_remaining().len() / 4 {
      return Err(format!("Vorbis comments count {comments_count} overflows the packet"));
    }

    let mut comments: Vec<Vec<u8>> = Vec::with_capacity(comments_count as usize);

    for index in 0..comments_count {
      let field: String = format!("comment {index}");
      let length: usize = reader.read_length(&format!("{field} length"))?;

      comments.push(reader.read_bytes(length, &field)?.to_vec());
    }

    let tail: Vec<u8> = reader.get_remaining().to_vec();

    if tail.first().is_none_or(|framing| framing & 1 == 0) {
      return Err(String::from("Vorbis comment packet lacks its framing bit"));
    }

    Ok(Self { vendor, comments, tail })
  }

  /// Returns the packet's bytes, the ones [`Self::read`] read unless [`Self::comments`] changed.
  pub(crate) fn write(&self) -> Result<Vec<u8>, String> {
    let mut packet: Vec<u8> = Self::MAGIC.to_vec();

    Self::write_length(&mut packet, self.vendor.len(), "vendor string")?;
    packet.extend_from_slice(&self.vendor);
    Self::write_length(&mut packet, self.comments.len(), "comments count")?;

    for comment in &self.comments {
      Self::write_length(&mut packet, comment.len(), "comment")?;
      packet.extend_from_slice(comment);
    }

    packet.extend_from_slice(&self.tail);

    Ok(packet)
  }

  fn write_length(packet: &mut Vec<u8>, length: usize, what: &str) -> Result<(), String> {
    let length: u32 = u32::narrow(length, what)?;

    packet.extend_from_slice(&length.to_le_bytes());

    Ok(())
  }
}
