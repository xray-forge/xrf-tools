use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::inspector::developer_inspector::DeveloperInspector;

/// Inspector panel: read freshness, last pick and absence reason, then collapsible sections, initially open, for
/// identity, placement, relations, schedule and concern tables. It draws a game-filled `DeveloperInspector` and holds
/// no state.
#[derive(Debug, Default)]
pub struct DeveloperInspectorPanel {
  inspector: DeveloperInspector,
}

impl DeveloperInspectorPanel {
  /// Returns the panel data for the game to fill.
  pub fn get_inspector_mut(&mut self) -> &mut DeveloperInspector {
    &mut self.inspector
  }

  /// Draws one label per line.
  fn show_lines(ui: &mut egui::Ui, lines: &[String]) {
    for line in lines {
      ui.add(egui::Label::new(line.as_str()).extend());
    }
  }
}

impl DeveloperPanel for DeveloperInspectorPanel {
  fn get_kind(&self) -> DeveloperPanelKind {
    DeveloperPanelKind::Inspector
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let inspector: &DeveloperInspector = &self.inspector;
    let weak: egui::Color32 = ui.visuals().weak_text_color();

    for line in [
      inspector.answer.map(DeveloperAnswerAge::describe),
      inspector.picked.clone(),
    ]
    .into_iter()
    .flatten()
    {
      ui.add(egui::Label::new(egui::RichText::new(line).color(weak)).extend());
    }

    // Wrapped to the width the panel has, so a long reason never sets that width.
    if let Some(absent) = &inspector.absent {
      ui.add(egui::Label::new(egui::RichText::new(absent).color(ui.visuals().warn_fg_color)).wrap());
    }

    if inspector.object.is_empty() {
      return;
    }

    DeveloperSection::show(ui, "Object", true, |ui| Self::show_lines(ui, &inspector.object));
    DeveloperSection::show(ui, "Place", true, |ui| Self::show_lines(ui, &inspector.place));
    DeveloperSection::show(ui, "Relations", true, |ui| Self::show_lines(ui, &inspector.relations));
    DeveloperSection::show(ui, "Schedule", true, |ui| Self::show_lines(ui, &inspector.schedule));
    DeveloperSection::show(ui, "Concerns", true, |ui| Self::show_lines(ui, &inspector.concerns));

    if !inspector.health.is_empty() {
      DeveloperSection::show(ui, "Health", true, |ui| Self::show_lines(ui, &inspector.health));
    }
  }
}
