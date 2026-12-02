use crate::panel::alife::developer_alife::DeveloperAlife;
use crate::panel::alife::developer_alife_request::DeveloperAlifeRequest;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::table::developer_table_view::DeveloperTableView;

/// A-Life panel: read freshness, then collapsible sections for status and nearest online objects (open initially), last
/// update, nearby squads and events, newest first. Clicking a row requests inspecting its object. It draws a
/// game-filled `DeveloperAlife` and holds no state.
#[derive(Debug, Default)]
pub struct DeveloperAlifePanel {
  alife: DeveloperAlife,
}

impl DeveloperAlifePanel {
  /// Returns the panel data for the game to fill.
  pub fn get_alife_mut(&mut self) -> &mut DeveloperAlife {
    &mut self.alife
  }

  /// Draws one label per line.
  fn show_lines(ui: &mut egui::Ui, lines: &[String]) {
    for line in lines {
      ui.add(egui::Label::new(line.as_str()).extend());
    }
  }
}

impl DeveloperPanel for DeveloperAlifePanel {
  fn get_kind(&self) -> DeveloperPanelKind {
    DeveloperPanelKind::Alife
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let alife: &DeveloperAlife = &self.alife;
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let mut asked: Option<DeveloperAlifeRequest> = None;

    ui.label(egui::RichText::new(alife.answer.describe()).color(weak));

    DeveloperSection::show(ui, "Status", true, |ui| Self::show_lines(ui, &alife.status));
    DeveloperSection::show(ui, "Last update", false, |ui| Self::show_lines(ui, &alife.update));
    DeveloperSection::show(ui, "Online nearest", true, |ui| {
      let empty: &str = alife.unmeasured.as_deref().unwrap_or("No object online but the player");

      asked = DeveloperTableView::show_clickable(ui, &alife.objects, empty).map(DeveloperAlifeRequest::Object);
    });
    DeveloperSection::show(ui, "Squads near", false, |ui| {
      let empty: &str = alife.unmeasured.as_deref().unwrap_or("No squad has a member online");

      asked = DeveloperTableView::show_clickable(ui, &alife.squads, empty)
        .map(DeveloperAlifeRequest::Squad)
        .or(asked);
    });
    DeveloperSection::show(ui, "Events", false, |ui| {
      asked = DeveloperTableView::show_clickable(ui, &alife.events, "A-Life told nothing yet")
        .map(DeveloperAlifeRequest::Event)
        .or(asked);
    });

    if let Some(ask) = asked {
      self.alife.ask(ask);
    }
  }
}
