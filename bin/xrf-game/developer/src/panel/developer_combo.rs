use crate::panel::developer_combo_empty::DeveloperComboEmpty;
use crate::panel::developer_combo_pick::DeveloperComboPick;

/// Panel picker of names, showing the pick or its empty word.
pub(crate) struct DeveloperCombo<'a> {
  /// Key egui uses to remember whether the list is open.
  pub key: &'a str,
  pub names: &'a [String],
  pub picked: Option<&'a String>,
  pub empty: DeveloperComboEmpty<'a>,
  /// Width in points.
  pub width: f32,
}

impl DeveloperCombo<'_> {
  /// Draws it into `ui`, returning the clicked entry, if any.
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
