/// Modules above its own that a file still uses.
pub(super) struct LayerException {
  /// Path within the crate's `src/`.
  pub(super) file: &'static str,
  pub(super) uses: &'static [&'static str],
}
