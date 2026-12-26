use serde::{Deserialize, Serialize};

/// Id of a transport opened by an [`crate::AudioServer`].
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(transparent)]
pub struct AudioTransportId(u32);

impl AudioTransportId {
  pub(crate) fn new(id: u32) -> Self {
    Self(id)
  }
}
