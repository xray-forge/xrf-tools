use crate::panel::alife::developer_alife::DeveloperAlife;
use crate::panel::alife::developer_alife_ask::DeveloperAlifeAsk;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::table::developer_table_view::DeveloperTableView;

/// The A-Life panel: how fresh its read is, then in sections a header opens or shuts, where A-Life stands and the
/// online objects nearest the player open at first, what the last update did, and the squads near the player. A row of
/// either list clicked asks to inspect its object. It draws a `DeveloperAlife` the game fills and holds nothing of its
/// own.
#[derive(Debug, Default)]
pub struct DeveloperAlifePanel {
  alife: DeveloperAlife,
}

impl DeveloperAlifePanel {
  /// The least width of the panel, in points: room for an object's section and name beside its numbers from the first
  /// build, as a window that widens later grows past the screen's edge before it is held back inside it.
  const WIDTH: f32 = 620.0;

  /// What the panel shows, for the game to fill.
  pub fn get_alife_mut(&mut self) -> &mut DeveloperAlife {
    &mut self.alife
  }

  /// `lines` a label each.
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
    let mut asked: Option<DeveloperAlifeAsk> = None;

    ui.set_min_width(Self::WIDTH);
    ui.label(egui::RichText::new(alife.answer.describe()).color(weak));

    DeveloperSection::show(ui, "Status", true, |ui| Self::show_lines(ui, &alife.status));
    DeveloperSection::show(ui, "Last update", false, |ui| Self::show_lines(ui, &alife.update));
    DeveloperSection::show(ui, "Online nearest", true, |ui| {
      let empty: &str = alife.unmeasured.as_deref().unwrap_or("No object online but the player");

      asked = DeveloperTableView::show_clickable(ui, &alife.objects, empty).map(DeveloperAlifeAsk::InspectObject);
    });
    DeveloperSection::show(ui, "Squads near", false, |ui| {
      let empty: &str = alife.unmeasured.as_deref().unwrap_or("No squad has a member online");

      asked = DeveloperTableView::show_clickable(ui, &alife.squads, empty)
        .map(DeveloperAlifeAsk::InspectSquad)
        .or(asked);
    });

    if let Some(ask) = asked {
      self.alife.ask(ask);
    }
  }
}
