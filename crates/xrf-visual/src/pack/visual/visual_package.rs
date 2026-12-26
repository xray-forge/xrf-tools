use crate::data::visual::geometry::visual_section::VisualSection;
use crate::data::visual::visual_description::VisualDescription;

/// Packed visual: its description and its buffer.
#[derive(Debug)]
pub struct VisualPackage {
  pub description: VisualDescription,
  pub buffer: Vec<u8>,
}

impl VisualPackage {
  /// Returns the floats of a section, cut short when the buffer ends inside it.
  pub(crate) fn read_f32_section(&self, section: VisualSection) -> Vec<f32> {
    self
      .get_section_bytes(section)
      .as_chunks::<{ size_of::<f32>() }>()
      .0
      .iter()
      .map(|bytes| f32::from_le_bytes(*bytes))
      .collect()
  }

  /// Returns the indices of a section, cut short when the buffer ends inside it.
  pub(crate) fn read_u16_section(&self, section: VisualSection) -> Vec<u16> {
    self
      .get_section_bytes(section)
      .as_chunks::<{ size_of::<u16>() }>()
      .0
      .iter()
      .map(|bytes| u16::from_le_bytes(*bytes))
      .collect()
  }

  /// Returns the bytes of a section.
  ///
  /// A section past the end of the buffer is a packer bug: it panics in a debug build and is cut short otherwise.
  fn get_section_bytes(&self, section: VisualSection) -> &[u8] {
    debug_assert!(
      (section.byte_offset as usize).saturating_add(section.byte_length as usize) <= self.buffer.len(),
      "section {section:?} must fit the buffer of {} bytes",
      self.buffer.len()
    );

    let start: usize = (section.byte_offset as usize).min(self.buffer.len());
    let end: usize = start
      .saturating_add(section.byte_length as usize)
      .min(self.buffer.len());

    &self.buffer[start..end]
  }
}
