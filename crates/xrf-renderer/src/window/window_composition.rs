/// What a window is composed into this frame (`WindowFrame::composition`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WindowComposition {
  /// Nothing: minimised or sized to nothing, it draws only its viewports' captures, which draw into textures of their
  /// own, and takes no image.
  Skipped,
  /// The image its swapchain gives, presented once drawn.
  Shown,
  /// Its stand-in (`RenderWindow::ready_stand_in`), hidden but drawn anyway: no image is taken from its swapchain or
  /// presented, and its captures copy out of the stand-in.
  Unseen,
}
