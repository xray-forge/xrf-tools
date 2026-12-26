use serde::{Deserialize, Serialize};

use crate::text::translation_variant::TranslationVariant;

/// Change to one translation entry, in either file format.
///
/// The value is a [`TranslationVariant`], so an edit can keep the array of lines a JSON source may hold.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TranslationEdit {
  /// Replaces the entry's value, the last one when the id repeats, or appends the entry.
  Set { id: String, value: TranslationVariant },
  /// Removes the entry with all its duplicates.
  Remove { id: String },
}

impl TranslationEdit {
  pub fn id(&self) -> &str {
    match self {
      Self::Set { id, .. } | Self::Remove { id } => id,
    }
  }
}
