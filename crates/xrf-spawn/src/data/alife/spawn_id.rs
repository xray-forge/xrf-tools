use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;

use crate::data::generic::stored_id::StoredId;

/// Id of an object in its built spawn (`m_tSpawnID`), unique there. Not the id of the running object.
///
/// Wider than the 16 bits a spawn packet stores, which only the packet's reader and writer convert.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct SpawnId(pub u32);

impl SpawnId {
  /// Id of an object no built spawn holds.
  pub const NONE: Self = Self(StoredId::NONE);

  /// Returns the id a spawn packet stores as `id`.
  pub(crate) fn of_stored(id: u16) -> Self {
    Self(StoredId::widen(id))
  }

  /// Returns the value a spawn packet stores for the id.
  ///
  /// # Errors
  ///
  /// Returns an error for an id the packet's 16 bits cannot hold.
  pub(crate) fn to_stored(self) -> XrfResult<u16> {
    StoredId::narrow(self.0, "Spawn id")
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
