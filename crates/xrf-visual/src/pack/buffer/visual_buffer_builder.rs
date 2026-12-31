use crate::data::visual::geometry::visual_section::VisualSection;

/// Packs attribute arrays into one little-endian buffer and returns the byte range of each.
///
/// Sections never overlap, and each starts aligned for a typed array view.
#[derive(Debug, Default)]
pub(crate) struct VisualBufferBuilder {
  buffer: Vec<u8>,
}

impl VisualBufferBuilder {
  /// Section alignment in bytes: a `Float32Array` view needs an offset that is a multiple of four.
  const ALIGNMENT: usize = 4;

  pub(crate) fn new() -> Self {
    Self::default()
  }

  /// Appends `f32` values and returns their byte range, without the alignment padding before it.
  pub(crate) fn push_f32_section(&mut self, values: &[f32]) -> VisualSection {
    self.push_encoded(values, f32::to_le_bytes)
  }

  /// Appends `u16` values and returns their byte range, without the alignment padding before it.
  pub(crate) fn push_u16_section(&mut self, values: &[u16]) -> VisualSection {
    self.push_encoded(values, u16::to_le_bytes)
  }

  /// Appends `u32` values and returns their byte range.
  pub(crate) fn push_u32_section(&mut self, values: &[u32]) -> VisualSection {
    self.push_encoded(values, u32::to_le_bytes)
  }

  /// Appends bytes and returns their byte range.
  pub(crate) fn push_u8_section(&mut self, values: &[u8]) -> VisualSection {
    self.push_section(values.len(), |buffer| buffer.extend_from_slice(values))
  }

  /// Appends `i32` values and returns their byte range.
  pub(crate) fn push_i32_section(&mut self, values: &[i32]) -> VisualSection {
    self.push_encoded(values, i32::to_le_bytes)
  }

  /// Appends `i16` values and returns their byte range.
  pub(crate) fn push_i16_section(&mut self, values: &[i16]) -> VisualSection {
    self.push_encoded(values, i16::to_le_bytes)
  }

  /// Returns the buffer length, including alignment padding.
  pub(crate) fn length(&self) -> u32 {
    Self::usize_to_u32(self.buffer.len())
  }

  /// Returns the packed bytes.
  pub(crate) fn into_buffer(self) -> Vec<u8> {
    self.buffer
  }

  /// Appends one section, writing the bytes of all values into space reserved once.
  fn push_encoded<const N: usize, V: Copy>(&mut self, values: &[V], encode: impl Fn(V) -> [u8; N]) -> VisualSection {
    self.push_section(size_of_val(values), |buffer| {
      let at: usize = buffer.len();

      buffer.resize(at + values.len() * N, 0);

      for (slot, value) in buffer[at..].as_chunks_mut::<N>().0.iter_mut().zip(values) {
        *slot = encode(*value);
      }
    })
  }

  fn push_section(&mut self, byte_length: usize, write: impl FnOnce(&mut Vec<u8>)) -> VisualSection {
    self.align();

    let byte_offset: usize = self.buffer.len();

    write(&mut self.buffer);

    debug_assert_eq!(
      self.buffer.len() - byte_offset,
      byte_length,
      "a section must write exactly the length it reported"
    );

    VisualSection {
      byte_offset: Self::usize_to_u32(byte_offset),
      byte_length: Self::usize_to_u32(byte_length),
    }
  }

  fn align(&mut self) {
    let remainder: usize = self.buffer.len() % Self::ALIGNMENT;

    if remainder != 0 {
      self.buffer.resize(self.buffer.len() + Self::ALIGNMENT - remainder, 0);
    }
  }

  /// Converts an offset to the `u32` of a section; the limit is about four thousand times the largest visual measured.
  fn usize_to_u32(value: usize) -> u32 {
    debug_assert!(u32::try_from(value).is_ok(), "a geometry buffer must fit a u32 offset");

    value as u32
  }
}
