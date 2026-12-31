use std::path::PathBuf;

use xrf_fs::HostLinkPolicy;
use xrf_job::JobHandle;

use crate::language::translation_language::TranslationLanguage;
use crate::project::events::translation_listener::TranslationListener;

pub struct TranslationBuildOptions {
  /// Job that receives progress and can cancel the run.
  pub job: JobHandle,
  /// Listener that receives the run's events, if any.
  pub listener: Option<TranslationListener>,
  pub is_sorted: bool,
  /// Host directory the string tables are written to.
  pub output_directory: PathBuf,
  pub language: TranslationLanguage,
  /// Treatment of a link already below `output_directory`.
  pub link_policy: HostLinkPolicy,
  /// Whether existing string tables are replaced; otherwise one stops the build before it writes any.
  pub is_forced: bool,
}
