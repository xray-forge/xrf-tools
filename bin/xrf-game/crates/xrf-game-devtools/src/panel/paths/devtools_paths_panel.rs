use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::paths::devtools_paths::DevtoolsPaths;
use crate::panel::table::devtools_table_view::DevtoolsTableView;

/// Creature paths panel: read freshness, then collapsible sections for the summary and the creatures nearest the
/// player, both open initially. Clicking a row requests inspecting its creature. It draws a game-filled `DevtoolsPaths`
/// and holds no state.
#[derive(Debug, Default)]
pub struct DevtoolsPathsPanel {
  paths: DevtoolsPaths,
}

impl DevtoolsPathsPanel {
  /// Returns the panel data for the game to fill.
  pub fn get_paths_mut(&mut self) -> &mut DevtoolsPaths {
    &mut self.paths
  }
}

impl DevtoolsPanel for DevtoolsPathsPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Paths
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let paths: &DevtoolsPaths = &self.paths;
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let mut asked: Option<usize> = None;

    ui.label(egui::RichText::new(paths.answer.describe()).color(weak));

    DevtoolsSection::show(ui, "Summary", true, |ui| {
      for line in &paths.summary {
        ui.add(egui::Label::new(line.as_str()).extend());
      }
    });
    DevtoolsSection::show(ui, "Creatures nearest", true, |ui| {
      asked = DevtoolsTableView::show_clickable(ui, &paths.creatures, "No creature is sent anywhere");
    });

    if let Some(row) = asked {
      self.paths.ask(row);
    }
  }
}
