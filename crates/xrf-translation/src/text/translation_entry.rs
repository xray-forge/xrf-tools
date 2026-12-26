use xrf_collections::OrderedMap;

use crate::text::translation_variant::TranslationVariant;

/// Text of one id by language. The engine shows the id itself for a missing or `null` language, which differs from an
/// empty string.
pub type TranslationEntry = OrderedMap<String, Option<TranslationVariant>>;
