use crate::panel::alife::devtools_alife::DevtoolsAlife;
use crate::panel::alife::devtools_alife_request::DevtoolsAlifeRequest;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::table::devtools_table_view::DevtoolsTableView;

/// A-Life panel: read freshness, then collapsible sections for status and nearest online objects (open initially), last
/// update, nearby squads and events, newest first. Clicking a row requests inspecting its object. It draws a
/// game-filled `DevtoolsAlife` and holds no state.
#[derive(Debug, Default)]
pub struct DevtoolsAlifePanel {
  alife: DevtoolsAlife,
}

impl DevtoolsAlifePanel {
  /// Returns the panel data for the game to fill.
  pub fn get_alife_mut(&mut self) -> &mut DevtoolsAlife {
    &mut self.alife
  }

  /// Draws one label per line.
  fn show_lines(ui: &mut egui::Ui, lines: &[String]) {
    for line in lines {
      ui.add(egui::Label::new(line.as_str()).extend());
    }
  }
}

impl DevtoolsPanel for DevtoolsAlifePanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Alife
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let alife: &DevtoolsAlife = &self.alife;
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let mut asked: Option<DevtoolsAlifeRequest> = None;

    ui.label(egui::RichText::new(alife.answer.describe()).color(weak));

    DevtoolsSection::show(ui, "Status", true, |ui| Self::show_lines(ui, &alife.status));
    DevtoolsSection::show(ui, "Last update", false, |ui| Self::show_lines(ui, &alife.update));
    DevtoolsSection::show(ui, "Online nearest", true, |ui| {
      let empty: &str = alife.unmeasured.as_deref().unwrap_or("No object online but the player");

      asked = DevtoolsTableView::show_clickable(ui, &alife.objects, empty).map(DevtoolsAlifeRequest::Object);
    });
    DevtoolsSection::show(ui, "Squads near", false, |ui| {
      let empty: &str = alife.unmeasured.as_deref().unwrap_or("No squad has a member online");

      asked = DevtoolsTableView::show_clickable(ui, &alife.squads, empty)
        .map(DevtoolsAlifeRequest::Squad)
        .or(asked);
    });
    DevtoolsSection::show(ui, "Events", false, |ui| {
      asked = DevtoolsTableView::show_clickable(ui, &alife.events, "A-Life told nothing yet")
        .map(DevtoolsAlifeRequest::Event)
        .or(asked);
    });

    if let Some(ask) = asked {
      self.alife.ask(ask);
    }
  }
}
