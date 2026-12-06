use std::path::PathBuf;

/// File or folder shipped beside the executable, found in the checkout in development builds, where `cargo make
/// fetch-sdks` or crate sources put it.
pub(crate) struct GameResource {
  /// Path beside a packaged executable.
  pub packaged: &'static str,
  /// Absolute checkout path.
  pub checkout: &'static str,
}

impl GameResource {
  /// Returns the first existing location: beside the executable, then the checkout.
  pub(crate) fn locate(&self) -> Option<PathBuf> {
    let beside: Option<PathBuf> = std::env::current_exe()
      .ok()
      .and_then(|executable| executable.parent().map(|directory| directory.join(self.packaged)));

    beside
      .into_iter()
      .chain([PathBuf::from(self.checkout)])
      .find(|path| path.exists())
  }
}
