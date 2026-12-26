use serde::{Deserialize, Serialize};

/// Placement of spatial sounds at the ears: a head-related transfer function for headphones, or panning between two
/// speakers. Dry sound always pans.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AudioSpatialization {
  #[default]
  Headphones,
  Speakers,
}
