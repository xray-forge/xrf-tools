use crate::panel::developer_combo_empty::DeveloperComboEmpty;
use crate::panel::developer_combo_pick::DeveloperComboPick;

/// A panel's list of names to pick one from, the one picked shown on it, or its empty word while none is.
pub(crate) struct DeveloperCombo<'a> {
  /// What names the list among the panel's, as egui keeps whether it is open.
  pub key: &'a str,
  pub names: &'a [String],
  pub picked: Option<&'a String>,
  pub empty: DeveloperComboEmpty<'a>,
  /// In points.
  pub width: f32,
}

impl DeveloperCombo<'_> {
  /// Draws it into `ui`, answering what was clicked in its list.
  pub(crate) fn show(self, ui: &mut egui::Ui) -> Option<DeveloperComboPick> {
    let (DeveloperComboEmpty::Shown(word) | DeveloperComboEmpty::Offered(word)) = self.empty;
    let mut clicked: Option<DeveloperComboPick> = None;

    egui::ComboBox::from_id_salt(self.key)
      .selected_text(egui::RichText::new(self.picked.map_or(word, String::as_str)).monospace())
      .width(self.width)
      .show_ui(ui, |ui| {
        // The list is a popup of its own, which the window's monospace does not reach.
        ui.style_mut().override_text_style = Some(egui::TextStyle::Monospace);

        if let DeveloperComboEmpty::Offered(word) = self.empty
          && ui.selectable_label(self.picked.is_none(), word).clicked()
        {
          clicked = Some(DeveloperComboPick::Empty);
        }

        for name in self.names {
          if ui.selectable_label(self.picked == Some(name), name).clicked() {
            clicked = Some(DeveloperComboPick::Name(name.clone()));
          }
        }
      });

    clicked
  }
}
