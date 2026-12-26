use xrf_error::{XrfError, XrfResult};

/// Allocates a zeroed buffer of a size declared by an archive, where `what` names its content for the error.
///
/// The size comes from an untrusted file, so a failed allocation is an error instead of an abort.
pub(crate) fn new_archive_buffer(size: usize, what: &str) -> XrfResult<Vec<u8>> {
  let mut buffer: Vec<u8> = Vec::new();

  buffer
    .try_reserve_exact(size)
    .map_err(|error| XrfError::invalid(format!("cannot allocate {size} bytes for {what}: {error}")))?;
  buffer.resize(size, 0u8);

  Ok(buffer)
}

#[cfg(test)]
mod tests {
  use super::new_archive_buffer;

  #[test]
  fn allocates_a_zeroed_buffer_of_the_declared_size() {
    assert_eq!(new_archive_buffer(4, "test entry").unwrap(), [0, 0, 0, 0]);
  }

  #[test]
  fn refuses_a_size_no_allocator_can_hold() {
    assert!(
      new_archive_buffer(usize::MAX, "test entry")
        .unwrap_err()
        .to_string()
        .contains("cannot allocate")
    );
  }
}
