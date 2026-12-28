use xrf_error::{XrfError, XrfResult};

/// A record count read from a file, untrusted until checked against the bytes that would hold the records.
///
/// Reserving memory for a hostile count aborts the process instead of failing the parse. The check requires `count`
/// records of at least `min_record_size` to fit in `budget`, both in the same unit. Understate the minimum:
/// overstating it rejects valid input.
///
/// ```
/// use xrf_bytes::DeclaredCount;
///
/// // Four records of at least 8 bytes fit in 32 remaining bytes; five do not.
/// let records: Vec<u64> = DeclaredCount::new(4, "test records").reserve(32, 8).unwrap();
///
/// assert_eq!(records.capacity(), 4);
/// assert!(DeclaredCount::new(5, "test records").ensure_fits(32, 8).is_err());
/// ```
#[derive(Clone, Copy, Debug)]
pub struct DeclaredCount<'a> {
  count: u64,
  /// Name of the records, used in the error.
  what: &'a str,
}

impl<'a> DeclaredCount<'a> {
  pub fn new(count: u64, what: &'a str) -> Self {
    Self { count, what }
  }

  /// Refuses the count when `count` records of at least `min_record_size` bytes cannot fit `budget` bytes.
  pub fn ensure_fits(self, budget: u64, min_record_size: u64) -> XrfResult {
    let max_count: u64 = budget / min_record_size.max(1);

    if self.count > max_count {
      return Err(XrfError::invalid(format!(
        "{} declares {} entries of at least {min_record_size} each, but only {budget} remain",
        self.what, self.count
      )));
    }

    Ok(())
  }

  /// Returns an empty vector with room for exactly the count, reserved fallibly after [`Self::ensure_fits`] accepts it.
  pub fn reserve<T>(self, budget: u64, min_record_size: u64) -> XrfResult<Vec<T>> {
    self.ensure_fits(budget, min_record_size)?;

    self.reserve_exact()
  }

  /// Returns a zeroed buffer of as many bytes as the count, allocated fallibly.
  ///
  /// It checks no budget. Use it to read or unpack bytes in one call, when nothing else limits their count.
  pub fn allocate_zeroed(self) -> XrfResult<Vec<u8>> {
    let mut buffer: Vec<u8> = self.reserve_exact()?;

    // In range: the reservation above refuses a count over the platform's limit.
    buffer.resize(self.count as usize, 0);

    Ok(buffer)
  }

  fn reserve_exact<T>(self) -> XrfResult<Vec<T>> {
    let capacity: usize = usize::try_from(self.count).map_err(|_| {
      XrfError::invalid(format!(
        "{} declares {} entries, over the platform limit",
        self.what, self.count
      ))
    })?;
    let mut vector: Vec<T> = Vec::new();

    vector.try_reserve_exact(capacity).map_err(|error| {
      XrfError::invalid(format!(
        "Cannot reserve {} entries for {}: {error}",
        self.count, self.what
      ))
    })?;

    Ok(vector)
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use super::DeclaredCount;

  #[test]
  fn allocates_a_zeroed_buffer_of_the_count() -> XrfResult {
    assert_eq!(DeclaredCount::new(4, "test bytes").allocate_zeroed()?, [0, 0, 0, 0]);
    assert!(DeclaredCount::new(u64::MAX, "test bytes").allocate_zeroed().is_err());

    Ok(())
  }

  #[test]
  fn accepts_count_that_fits_the_budget() -> XrfResult {
    DeclaredCount::new(4, "test records").ensure_fits(32, 8)?;
    DeclaredCount::new(4, "test records").ensure_fits(33, 8)?;
    DeclaredCount::new(0, "test records").ensure_fits(0, 8)?;

    Ok(())
  }

  #[test]
  fn rejects_count_larger_than_the_budget_allows() {
    assert_eq!(
      DeclaredCount::new(5, "test records")
        .ensure_fits(32, 8)
        .unwrap_err()
        .to_string(),
      "Invalid error: test records declares 5 entries of at least 8 each, but only 32 remain"
    );
  }

  #[test]
  fn rejects_impossible_count_without_reserving_it() {
    let error: String = DeclaredCount::new(u64::from(u32::MAX), "test records")
      .reserve::<u64>(4, 8)
      .unwrap_err()
      .to_string();

    assert!(
      error.contains("declares 4294967295 entries"),
      "Unexpected error: {error}"
    );
  }

  #[test]
  fn reserves_exactly_the_declared_count() -> XrfResult {
    let vector: Vec<u64> = DeclaredCount::new(4, "test records").reserve(32, 8)?;

    assert!(vector.is_empty(), "Expect an empty vector");
    assert_eq!(vector.capacity(), 4, "Expect capacity for the declared count");

    Ok(())
  }

  #[test]
  fn treats_a_zero_minimum_as_one() {
    let error: String = DeclaredCount::new(9, "test records")
      .ensure_fits(8, 0)
      .unwrap_err()
      .to_string();

    assert!(error.contains("only 8 remain"), "Unexpected error: {error}");
  }
}
