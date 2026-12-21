use crate::panel::devtools_held_input::DevtoolsHeldInput;

/// Panel one-line text field entered with Enter: it shows `value`, or the draft typed into it while focused.
pub(crate) struct DevtoolsField<'a> {
  /// Key of its draft among the panel's.
  pub key: &'a str,
  pub value: &'a str,
  /// Width in points.
  pub width: f32,
}

impl DevtoolsField<'_> {
  /// Draws it into `ui`, keeping its draft in `held`. Returns the trimmed value entered with Enter when non-empty and
  /// changed, as the console line takes values.
  pub(crate) fn show(self, ui: &mut egui::Ui, held: &mut DevtoolsHeldInput<String>) -> Option<String> {
    let mut text: String = held.get(self.key).cloned().unwrap_or_else(|| self.value.to_owned());
    // At least its width, as egui narrows a field to the width offered and a window sized to its content offers no
    // more than the rest took.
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
