use std::num::NonZeroUsize;

/// How the game sets the host up once: the egui passes a build may take, and characters never typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlaySetup {
  /// Most egui passes a build takes, as content that measures itself asks for another to settle its layout.
  pub passes: NonZeroUsize,
  /// Characters dropped from what is typed, such as a key's own character arriving as text with the key it opens.
  pub ignored_text: &'static [char],
}

impl Default for OverlaySetup {
  /// One pass a build, every character typed.
  fn default() -> Self {
    Self {
      passes: NonZeroUsize::MIN,
      ignored_text: &[],
    }
  }
}
