use crate::panel::devtools_combo_empty::DevtoolsComboEmpty;
use crate::panel::devtools_combo_pick::DevtoolsComboPick;

/// Panel picker of names, showing the pick or its empty word.
pub(crate) struct DevtoolsCombo<'a> {
  /// Key egui uses to remember whether the list is open.
  pub key: &'a str,
  pub names: &'a [String],
  pub picked: Option<&'a String>,
  pub empty: DevtoolsComboEmpty<'a>,
  /// Width in points.
  pub width: f32,
}

impl DevtoolsCombo<'_> {
  /// Draws it into `ui`, returning the clicked entry, if any.
  pub(crate) fn show(self, ui: &mut egui::Ui) -> Option<DevtoolsComboPick> {
    let (DevtoolsComboEmpty::Shown(word) | DevtoolsComboEmpty::Offered(word)) = self.empty;
    let mut clicked: Option<DevtoolsComboPick> = None;

    egui::ComboBox::from_id_salt(self.key)
      .selected_text(egui::RichText::new(self.picked.map_or(word, String::as_str)).monospace())
      .width(self.width)
      .show_ui(ui, |ui| {
        // The list is a popup of its own, which the window's monospace does not reach.
        ui.style_mut().override_text_style = Some(egui::TextStyle::Monospace);

        if let DevtoolsComboEmpty::Offered(word) = self.empty
          && ui.selectable_label(self.picked.is_none(), word).clicked()
        {
          clicked = Some(DevtoolsComboPick::Empty);
        }

        for name in self.names {
          if ui.selectable_label(self.picked == Some(name), name).clicked() {
            clicked = Some(DevtoolsComboPick::Name(name.clone()));
          }
        }
      });

    clicked
  }
}
