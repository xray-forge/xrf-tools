use crate::panel::about::devtools_about::DevtoolsAbout;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::property::devtools_property_list::DevtoolsPropertyList;

/// Panel that tells what the running instance is, drawn from a `DevtoolsAbout`: a button that copies everything, then a
/// folding section per title, open at first.
#[derive(Debug, Default)]
pub struct DevtoolsAboutPanel {
  about: DevtoolsAbout,
}

impl DevtoolsAboutPanel {
  /// Returns the panel data for the game to fill.
  pub fn get_about_mut(&mut self) -> &mut DevtoolsAbout {
    &mut self.about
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
      DevtoolsSection::show(ui, &section.title, true, |ui| {
        DevtoolsPropertyList::show(ui, &section.rows);
      });
    }
  }
}
