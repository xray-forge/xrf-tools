use crate::panel::developer_draft::DeveloperDraft;

/// A panel's one-line field, its value edited as text and entered with Enter: it shows `value`, or the draft typed into
/// it while it had the keyboard in the last build. A draft is kept only by a field drawn with the keyboard, so it never
/// outlives its field: shut away or gone, the field is drawn again from its value.
pub(crate) struct DeveloperField<'a> {
  /// What names the field among the panel's, as its draft is kept.
  pub key: &'a str,
  pub value: &'a str,
  /// In points.
  pub width: f32,
}

impl DeveloperField<'_> {
  /// Draws it into `ui`, `last` being the draft the panel kept from the last build and `next` where it keeps this
  /// build's; answers the value Enter entered, without its outer spaces, where it is not empty and differs from the
  /// field's value, as the console's line takes a value.
  pub(crate) fn show(
    self,
    ui: &mut egui::Ui,
    last: Option<&DeveloperDraft>,
    next: &mut Option<DeveloperDraft>,
  ) -> Option<String> {
    let mut text: String = last
      .filter(|draft| draft.key == self.key)
      .map_or_else(|| self.value.to_owned(), |draft| draft.text.clone());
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
      *next = Some(DeveloperDraft {
        key: self.key.to_owned(),
        text,
      });
    }

    None
  }
}
