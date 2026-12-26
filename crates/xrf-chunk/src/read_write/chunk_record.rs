use crate::bytes::xray_bytes::XrayBytes;

/// A value stored as exactly `SIZE` bytes, where every byte pattern is a valid value.
///
/// Arrays of records read and write in one pass over their bytes ([`crate::ChunkReader::read_records`],
/// [`crate::ChunkWriter::write_records`]); one stream call per field is about 9 times slower for a vertex-sized record.
/// A record that also reads on its own implements [`crate::ChunkReadWrite`] through [`Self::decode`] and
/// [`Self::encode`], so its layout is stated once.
///
/// `SIZE` is inferred, so a call names only the type: `let faces: Vec<Face> = reader.read_records(count, "faces")?`.
pub trait ChunkRecord<const SIZE: usize>: Sized {
  fn decode(bytes: &[u8; SIZE]) -> Self;

  fn encode(&self) -> [u8; SIZE];
}

impl ChunkRecord<2> for u16 {
  #[inline]
  fn decode(bytes: &[u8; 2]) -> Self {
    XrayBytes::read_u16(bytes)
  }

  #[inline]
  fn encode(&self) -> [u8; 2] {
    self.to_le_bytes()
  }
}

impl ChunkRecord<4> for u32 {
  #[inline]
  fn decode(bytes: &[u8; 4]) -> Self {
    XrayBytes::read_u32(bytes)
  }

  #[inline]
  fn encode(&self) -> [u8; 4] {
    self.to_le_bytes()
  }
}

impl ChunkRecord<4> for f32 {
  #[inline]
  fn decode(bytes: &[u8; 4]) -> Self {
    XrayBytes::read_f32(bytes)
  }

  #[inline]
  fn encode(&self) -> [u8; 4] {
    self.to_le_bytes()
  }
}
