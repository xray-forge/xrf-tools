use std::path::PathBuf;

use xrf_fs::HostLinkPolicy;
use xrf_job::JobHandle;
use xrf_vfs::XrayRoots;

use crate::language::translation_language::TranslationLanguage;
use crate::project::events::translation_listener::TranslationListener;

/// Input, output and policies of one import run.
pub struct TranslationParseOptions {
  /// Job that receives progress and can cancel the run.
  pub job: JobHandle,
  /// Listener that receives the run's events, if any.
  pub listener: Option<TranslationListener>,
  /// Roots holding the XML, read through the VFS, archives included.
  pub roots: XrayRoots,
  /// Prefix of the tables inside the roots, or `None` to find it.
  pub prefix: Option<String>,
  /// Language of every entry read; never `All`.
  pub language: TranslationLanguage,
  /// Directory of the JSON sources, which may already hold some.
  pub output_directory: PathBuf,
  /// File name of the only table to import, or `None` for all.
  pub file: Option<String>,
  /// Whether read text replaces existing text that differs.
  pub is_overwrite: bool,
  /// Whether to report the changes without writing them.
  pub is_dry_run: bool,
  /// Treatment of a link already below `output_directory`.
  pub link_policy: HostLinkPolicy,
}
