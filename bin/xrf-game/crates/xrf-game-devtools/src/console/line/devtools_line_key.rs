/// Key press that acts on the console line instead of typing into it. The presses are taken from a build's input before
/// any field is drawn, and applied in order once the line holds the text typed in the same build.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DevtoolsLineKey {
  /// Enter: runs the line as it stands.
  Submit,
  /// Tab: completes the line, or moves to the next suggestion once nothing more completes.
  Complete,
  /// Shift+Tab: moves to the previous suggestion.
  CompleteBack,
  /// Up: the suggestion above, or the line entered before.
  Up,
  /// Down: the suggestion below, or the line entered after.
  Down,
}

impl DevtoolsLineKey {
  /// Takes the presses out of `ui`'s input, in the order pressed.
  pub(crate) fn take(ui: &egui::Ui) -> Vec<Self> {
    let mut taken: Vec<Self> = Vec::new();

    ui.input_mut(|input| {
      input.events.retain(|event| match Self::find(event) {
        Some(key) => {
          taken.push(key);

          false
        }
        None => true,
      });
    });

    taken
  }

  /// Returns the press that `event` makes; `None` for a release, another key, or one held with Control.
  fn find(event: &egui::Event) -> Option<Self> {
    let egui::Event::Key {
      key,
      pressed: true,
      modifiers,
      ..
    } = event
    else {
      return None;
    };

    if modifiers.ctrl || modifiers.command {
      return None;
    }

    match key {
      egui::Key::Enter => Some(Self::Submit),
      egui::Key::Tab if modifiers.shift => Some(Self::CompleteBack),
      egui::Key::Tab => Some(Self::Complete),
      egui::Key::ArrowUp => Some(Self::Up),
      egui::Key::ArrowDown => Some(Self::Down),
      _ => None,
    }
  }
}
