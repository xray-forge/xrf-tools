use xrf_visual::VisualSection;

/// Returns the bytes of a pack's section, or an empty slice when it runs past the pack.
pub fn get_section_bytes<'a>(buffer: &'a [u8], section: &VisualSection) -> &'a [u8] {
  let start: usize = section.byte_offset as usize;

  buffer
    .get(start..start.saturating_add(section.byte_length as usize))
    .unwrap_or_default()
}

/// Reads a copy of a section's values, whatever the pack's alignment, and drops a partial value at the end.
pub fn read_pods<T: bytemuck::Pod>(buffer: &[u8], section: &VisualSection) -> Vec<T> {
  let bytes: &[u8] = get_section_bytes(buffer, section);

  bytemuck::pod_collect_to_vec(&bytes[..bytes.len() - bytes.len() % size_of::<T>()])
}
