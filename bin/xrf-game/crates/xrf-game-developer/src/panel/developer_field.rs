use crate::panel::developer_draft::DeveloperDraft;

/// Panel one-line text field entered with Enter: it shows `value`, or the draft from the last build while focused.
/// Drafts live only while the field is drawn focused, so a hidden or removed field redraws from its value.
pub(crate) struct DeveloperField<'a> {
  /// Key of its draft among the panel's.
  pub key: &'a str,
  pub value: &'a str,
  /// Width in points.
  pub width: f32,
}

impl DeveloperField<'_> {
  /// Draws it into `ui`, with `last` holding the previous draft and `next` receiving this build's. Returns the trimmed
  /// value entered with Enter when non-empty and changed, as the console line takes values.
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
