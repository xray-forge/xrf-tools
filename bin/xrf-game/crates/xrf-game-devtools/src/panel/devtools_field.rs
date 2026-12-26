use crate::panel::devtools_held_input::DevtoolsHeldInput;

/// One-line text field of a panel, entered with Enter. While focused it shows the draft typed into it.
pub(crate) struct DevtoolsField<'a> {
  /// Key of the draft, unique in the panel.
  pub key: &'a str,
  pub value: &'a str,
  /// Width in points.
  pub width: f32,
}

impl DevtoolsField<'_> {
  /// Draws the field into `ui`, keeping its draft in `held`. Returns the trimmed text entered with Enter, when not
  /// empty and changed.
  pub(crate) fn show(self, ui: &mut egui::Ui, held: &mut DevtoolsHeldInput<String>) -> Option<String> {
    let mut text: String = held.get(self.key).cloned().unwrap_or_else(|| self.value.to_owned());
    // egui would narrow the field to the width offered, which in a window sized to its content is only what the rest
    // took.
    let field = ui.add(
      egui::TextEdit::singleline(&mut text)
        .font(egui::TextStyle::Monospace)
        .desired_width(self.width)
        .min_size(egui::vec2(self.width, 0.0)),
    );

    if field.lost_focus() {
      let value: &str = text.trim();

      return (ui.input(|input| input.key_pressed(egui::Key::Enter)) && !value.is_empty() && value != self.value)
        .then(|| value.to_owned());
    }

    if field.has_focus() {
      held.hold(self.key, text);
    }

    None
  }
}
