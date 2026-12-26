use serde::{Deserialize, Serialize};
use xrf_collections::OrderedMap;

use crate::project::describe::translation_source::TranslationSource;
use crate::text::translation_entry::TranslationEntry;

/// Translation file, with the source of each language's copy.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationFile {
  /// Source of each language; every language of a JSON file has the same one.
  ///
  /// Editability differs by language, since one may come from a `.db` volume and the next from disk.
  #[cfg_attr(
    feature = "typescript-bindings",
    specta(type = xrf_collections::HashMap<String, TranslationSource>)
  )]
  pub sources: OrderedMap<String, TranslationSource>,
  #[cfg_attr(
    feature = "typescript-bindings",
    specta(type = xrf_collections::HashMap<String, xrf_collections::HashMap<String, Option<crate::text::translation_variant::TranslationVariant>>>)
  )]
  pub entries: OrderedMap<String, TranslationEntry>,
}

impl TranslationFile {
  /// Returns whether every language's copy can be written back; one language's own source says whether that one can.
  pub fn is_editable(&self) -> bool {
    !self.sources.is_empty() && self.sources.values().all(TranslationSource::is_editable)
  }
}
