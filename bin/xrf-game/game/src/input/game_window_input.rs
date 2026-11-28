use xrf_game_platform::{PlatformEvent, PlatformEventKind};

/// Whether the window's own input plays: its keyboard, mouse and gamepads, and its focus, which lets held keys go.
/// Ignored, only what a layer feeds plays (the control endpoint's input), so a run an agent drives holds the pose it
/// was given whatever reaches the focused window; the window's close and resize are its own either way.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum GameWindowInput {
  #[default]
  Taken,
  Ignored,
}

impl GameWindowInput {
  /// Lets go of the window's events this does not take from `events`, as the platform delivered them.
  pub(crate) fn filter(self, events: &mut Vec<PlatformEvent>) {
    if self == Self::Ignored {
      events.retain(|event| !Self::is_input(&event.kind));
    }
  }

  /// Whether `kind` is input rather than the window's own news.
  fn is_input(kind: &PlatformEventKind) -> bool {
    match kind {
      PlatformEventKind::Quit | PlatformEventKind::Resized { .. } | PlatformEventKind::Shown { .. } => false,
      PlatformEventKind::Focused { .. }
      | PlatformEventKind::Key { .. }
      | PlatformEventKind::Text { .. }
      | PlatformEventKind::MouseMoved { .. }
      | PlatformEventKind::MouseButton { .. }
      | PlatformEventKind::MouseWheel { .. }
      | PlatformEventKind::GamepadAdded { .. }
      | PlatformEventKind::GamepadRemoved { .. }
      | PlatformEventKind::GamepadButton { .. }
      | PlatformEventKind::GamepadAxis { .. } => true,
    }
  }
}
