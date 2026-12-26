use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

use crate::volume::archive_constants::{DESCRIPTOR_ROW_FIELDS_SIZE, DESCRIPTOR_ROW_SIZE_FIELD_SIZE};

/// Validated Windows-1251 name with the declared size of its descriptor row.
pub(super) struct DescriptorName {
  pub(super) encoded: Vec<u8>,
  /// Leading field of the row: the number of bytes after it.
  pub(super) declared_size: u16,
}

impl DescriptorName {
  /// Encodes a name as Windows-1251, refusing one no descriptor row can record.
  pub(super) fn encode(name: &str) -> XrfResult<Self> {
    let encoded: Vec<u8> = XrayEncoding::WINDOWS_1251.encode(name).map_err(|error| {
      XrfError::invalid(format!(
        "File name '{name}' cannot be written as windows-1251, which the engine requires: {error}"
      ))
    })?;

    let declared_size: u16 = u16::try_from(encoded.len() + usize::from(DESCRIPTOR_ROW_FIELDS_SIZE))
      .map_err(|_| XrfError::invalid(format!("File name '{name}' is too long for a descriptor row")))?;

    Ok(Self { encoded, declared_size })
  }

  /// Returns the size of the whole row in bytes, its size field included.
  pub(super) fn get_row_size(&self) -> u64 {
    u64::from(DESCRIPTOR_ROW_SIZE_FIELD_SIZE) + u64::from(self.declared_size)
  }
}

#[cfg(test)]
mod tests {
  use super::DescriptorName;

  #[test]
  fn a_cyrillic_name_costs_one_byte_per_character() {
    // Windows-1251 is single-byte, so the row is shorter than the UTF-8 name.
    let name: DescriptorName = DescriptorName::encode("configs\\текст.ltx").expect("name encodes");

    assert_eq!(name.get_row_size(), "configs\\текст.ltx".chars().count() as u64 + 18);
  }

  #[test]
  fn a_name_the_engine_could_not_read_never_reaches_a_row() {
    assert!(DescriptorName::encode("configs\\ロゴ.ltx").is_err());
  }
}
