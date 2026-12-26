use crate::project::parse::translation_merge_outcome::TranslationMergeOutcome;
use crate::text::translation_json::TranslationJson;

/// Source with one language's table merged into it by [`crate::project::parse::translation_merger::TranslationMerger`],
/// and the counts of the merge.
#[derive(Debug)]
pub(crate) struct TranslationMergeResult {
  pub json: TranslationJson,
  pub outcome: TranslationMergeOutcome,
}
