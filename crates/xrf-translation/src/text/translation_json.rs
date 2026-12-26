use xrf_collections::OrderedMap;

use crate::text::translation_entry::TranslationEntry;

/// Entries of one source file by id.
pub type TranslationJson = OrderedMap<String, TranslationEntry>;
