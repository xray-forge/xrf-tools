use xrf_error::{XrfError, XrfResult};

/// The 16 bits a spawn file stores an id in, converted to and from the 32 used in memory. The largest means no id.
pub(crate) struct StoredId;

impl StoredId {
  /// An id in memory that names nothing.
  pub(crate) const NONE: u32 = u32::MAX;

  /// The stored value for [`Self::NONE`].
  const STORED_NONE: u16 = u16::MAX;

  /// Returns the id stored as `id`.
  pub(crate) fn widen(id: u16) -> u32 {
    match id {
      Self::STORED_NONE => Self::NONE,
      id => u32::from(id),
    }
  }

  /// Returns the value stored for `id`; `name` names the kind of id in the error.
  ///
  /// # Errors
  ///
  /// Returns an error for an id that 16 bits cannot hold, or that would read back as [`Self::NONE`].
  pub(crate) fn narrow(id: u32, name: &str) -> XrfResult<u16> {
    if id == Self::NONE {
      return Ok(Self::STORED_NONE);
    }

    u16::try_from(id)
      .ok()
      .filter(|id| *id != Self::STORED_NONE)
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "{name} {id} is past {}, the last a spawn file stores",
          Self::STORED_NONE - 1
        ))
      })
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use crate::data::generic::stored_id::StoredId;

  #[test]
  fn keeps_every_stored_value_through_a_read_and_a_write() -> XrfResult {
    for id in 0..=u16::MAX {
      assert_eq!(StoredId::narrow(StoredId::widen(id), "Spawn id")?, id);
    }

    assert_eq!(StoredId::widen(65_534), 65_534);
    assert_eq!(StoredId::widen(65_535), StoredId::NONE);

    Ok(())
  }

  #[test]
  fn refuses_to_store_an_id_that_would_be_cut_or_read_as_none() {
    for id in [65_535, 65_536, u32::MAX - 1] {
      let error: String = StoredId::narrow(id, "Spawn id")
        .expect_err("an id past the stored ones")
        .to_string();

      assert!(error.contains(&format!("Spawn id {id} is past 65534")), "{error}");
    }
  }
}
