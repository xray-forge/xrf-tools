use xrf_error::{XrfError, XrfResult};

/// A fixed-width format field an in-memory length is narrowed into on write, where a bare `as` would silently truncate.
///
/// ```
/// use xrf_chunk::FormatWidth;
///
/// assert_eq!(u16::narrow(300, "bones").unwrap(), 300);
/// assert!(u8::narrow(300, "bones").is_err());
/// ```
pub trait FormatWidth: Sized + TryFrom<usize> {
  const LABEL: &'static str;

  /// `value` as this field, or an invalid error naming `what` when it does not fit.
  fn narrow(value: usize, what: &str) -> XrfResult<Self> {
    Self::try_from(value)
      .map_err(|_| XrfError::new_invalid_error(format!("{what} exceeds the {} format limit", Self::LABEL)))
  }
}

impl FormatWidth for u8 {
  const LABEL: &'static str = "u8";
}

impl FormatWidth for u16 {
  const LABEL: &'static str = "u16";
}

impl FormatWidth for u32 {
  const LABEL: &'static str = "u32";
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use super::FormatWidth;

  #[test]
  fn narrows_a_length_that_fits_its_format_field() -> XrfResult {
    assert_eq!(u8::narrow(255, "test records")?, 255u8);
    assert_eq!(u16::narrow(65535, "test records")?, 65535u16);
    assert_eq!(u32::narrow(u32::MAX as usize, "test records")?, u32::MAX);

    Ok(())
  }

  #[test]
  fn rejects_a_length_past_its_format_field() {
    assert_eq!(
      u8::narrow(256, "test records").unwrap_err().to_string(),
      "Invalid error: test records exceeds the u8 format limit"
    );
    assert_eq!(
      u16::narrow(65536, "test records").unwrap_err().to_string(),
      "Invalid error: test records exceeds the u16 format limit"
    );
    // The u32 boundary is reachable here and nowhere else: the method takes a length rather than a collection.
    assert_eq!(
      u32::narrow(u32::MAX as usize + 1, "test records")
        .unwrap_err()
        .to_string(),
      "Invalid error: test records exceeds the u32 format limit"
    );
  }
}
