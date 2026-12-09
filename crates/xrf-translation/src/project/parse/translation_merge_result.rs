use crate::project::parse::translation_merge_outcome::TranslationMergeOutcome;
use crate::text::translation_json::TranslationJson;

/// A source with one language's table merged into it ([`crate::project::parse::translation_merger::TranslationMerger`]),
/// and what the merge did.
#[derive(Debug)]
pub(crate) struct TranslationMergeResult {
  pub json: TranslationJson,
  pub outcome: TranslationMergeOutcome,
}
