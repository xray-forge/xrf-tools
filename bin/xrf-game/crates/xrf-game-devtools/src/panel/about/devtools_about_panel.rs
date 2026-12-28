use crate::panel::about::devtools_about::DevtoolsAbout;
use crate::panel::about::devtools_about_row::DevtoolsAboutRow;
use crate::panel::devtools_monospace::DevtoolsMonospace;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;

/// Panel that tells what the running instance is, drawn from a `DevtoolsAbout`: a button that copies everything, then a
/// folding section per title, open at first.
#[derive(Debug, Default)]
pub struct DevtoolsAboutPanel {
  about: DevtoolsAbout,
}

impl DevtoolsAboutPanel {
  /// Most characters of a value on one line; a longer one, such as a path, wraps.
  const VALUE_CHARS: usize = 64;

  /// Returns the panel data for the game to fill.
  pub fn get_about_mut(&mut self) -> &mut DevtoolsAbout {
    &mut self.about
  }

  /// Draws `rows` with their values in one column.
  fn show_rows(ui: &mut egui::Ui, rows: &[DevtoolsAboutRow]) {
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let widest: usize = rows
      .iter()
      .map(|row| row.label.chars().count())
      .max()
      .unwrap_or_default();

    for DevtoolsAboutRow { label, value } in rows {
      ui.horizontal_top(|ui| {
        let label: egui::RichText = egui::RichText::new(format!("{label:<widest$}")).monospace().color(weak);

        ui.add(egui::Label::new(label).extend());
        ui.vertical(|ui| {
          ui.set_max_width(DevtoolsMonospace::measure(ui, Self::VALUE_CHARS));
          ui.add(egui::Label::new(egui::RichText::new(value).monospace()).wrap());
        });
      });
    }
  }
}

impl DevtoolsPanel for DevtoolsAboutPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::About
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    if ui.button("Copy all").clicked() {
      ui.copy_text(self.about.text.clone());
    }

    for section in &self.about.sections {
      DevtoolsSection::show(ui, &section.title, true, |ui| Self::show_rows(ui, &section.rows));
    }
  }
}
