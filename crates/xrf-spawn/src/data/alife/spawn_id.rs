use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};

/// Id of an object in its built spawn (`m_tSpawnID`), unique there. Not the id of the running object.
///
/// Wider than the 16 bits a spawn packet stores, which only the packet's reader and writer convert.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct SpawnId(pub u32);

impl SpawnId {
  /// Id of an object no built spawn holds.
  pub const NONE: Self = Self(u32::MAX);

  /// A packet's value for [`Self::NONE`].
  const PACKET_NONE: u16 = u16::MAX;

  /// Returns the id a spawn packet stores as `id`.
  pub(crate) fn of_packet(id: u16) -> Self {
    match id {
      Self::PACKET_NONE => Self::NONE,
      id => Self(u32::from(id)),
    }
  }

  /// Returns the value a spawn packet stores for the id.
  ///
  /// # Errors
  ///
  /// Returns an error for an id the packet's 16 bits cannot hold, or would read back as [`Self::NONE`].
  pub(crate) fn to_packet(self) -> XrfResult<u16> {
    if self == Self::NONE {
      return Ok(Self::PACKET_NONE);
    }

    u16::try_from(self.0)
      .ok()
      .filter(|id| *id != Self::PACKET_NONE)
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "Spawn id {self} is past {}, the last a spawn packet stores",
          Self::PACKET_NONE - 1
        ))
      })
  }
}

impl Default for SpawnId {
  /// Returns [`Self::NONE`], as zero is the first object's id.
  fn default() -> Self {
    Self::NONE
  }
}

impl Display for SpawnId {
  /// Writes the number alone.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    self.0.fmt(formatter)
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use crate::data::alife::spawn_id::SpawnId;

  #[test]
  fn keeps_every_packet_value_through_a_read_and_a_write() -> XrfResult {
    for id in 0..=u16::MAX {
      assert_eq!(SpawnId::of_packet(id).to_packet()?, id);
    }

    assert_eq!(SpawnId::of_packet(65_534), SpawnId(65_534));
    assert_eq!(SpawnId::of_packet(65_535), SpawnId::NONE);

    Ok(())
  }

  #[test]
  fn refuses_to_store_an_id_a_packet_would_cut_or_read_as_none() {
    for id in [65_535, 65_536, u32::MAX - 1] {
      let error: String = SpawnId(id)
        .to_packet()
        .expect_err("an id past the packet's")
        .to_string();

      assert!(error.contains(&format!("Spawn id {id} is past 65534")), "{error}");
    }
  }
}
