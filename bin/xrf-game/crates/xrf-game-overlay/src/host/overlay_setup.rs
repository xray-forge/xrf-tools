use std::num::NonZeroUsize;

/// One-time setup of the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlaySetup {
  /// Most egui passes a build takes; content that measures itself needs another to settle its layout.
  pub passes: NonZeroUsize,
  /// Characters dropped from typed text, such as the one produced by the console's key.
  pub ignored_text: &'static [char],
}

impl Default for OverlaySetup {
  /// Creates a setup with one pass a build and no ignored characters.
  fn default() -> Self {
    Self {
      passes: NonZeroUsize::MIN,
      ignored_text: &[],
    }
  }
}
