use std::path::PathBuf;

use xrf_fs::HostLinkPolicy;
use xrf_vfs::XrayRoots;

use crate::language::translation_language::TranslationLanguage;
use crate::project::events::translation_listener::TranslationListener;

/// What one import run was asked to do.
pub struct TranslationParseOptions {
  /// Where progress goes and where cancellation comes from.
  pub job: xrf_job::JobHandle,
  /// What hears the run's events as they happen, or nothing.
  pub listener: Option<TranslationListener>,
  /// Roots holding the raw XML, read through the VFS so an installation imports like a loose tree.
  pub roots: XrayRoots,
  /// Where inside those roots to look, or nothing to let the run resolve it.
  pub prefix: Option<String>,
  /// The language every entry this run reads is filed under. Never `All`.
  pub language: TranslationLanguage,
  /// Directory the JSON sources are written to, which may already hold some.
  pub output_directory: PathBuf,
  /// Restrict the run to one table, by the file name it has in the scope.
  pub file: Option<String>,
  /// Let incoming text replace existing text that differs, instead of keeping what is there.
  pub is_overwrite: bool,
  /// Do everything except write, so a caller can see what a run would change.
  pub is_dry_run: bool,
  /// What to do with a link already below `output_directory`.
  pub link_policy: HostLinkPolicy,
}
