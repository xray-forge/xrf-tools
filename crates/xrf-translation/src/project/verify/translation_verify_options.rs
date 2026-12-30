use xrf_job::JobHandle;

use crate::language::translation_language::TranslationLanguage;
use crate::project::events::translation_listener::TranslationListener;

pub struct TranslationVerifyOptions {
  /// Job that receives progress and can cancel the run.
  pub job: JobHandle,
  pub is_strict: bool,
  /// Listener that receives the run's events, if any.
  pub listener: Option<TranslationListener>,
  pub language: TranslationLanguage,
  /// Whether to build a finding for every missing translation, and not only count them.
  ///
  /// A mod with two of the eight languages can have about 150,000 of them.
  pub is_detailed: bool,
}
