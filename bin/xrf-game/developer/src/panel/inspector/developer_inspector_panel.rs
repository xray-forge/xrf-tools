use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::inspector::developer_inspector::DeveloperInspector;

/// The inspector: how fresh its read is, what the last pick met and why no object shows where none does, then the
/// object in sections a header opens or shuts, all open at first: who it is, where it stands, its relations, its
/// schedule and its concern tables. It draws a `DeveloperInspector` the game fills and holds nothing of its own.
#[derive(Debug, Default)]
pub struct DeveloperInspectorPanel {
  inspector: DeveloperInspector,
}

impl DeveloperInspectorPanel {
  /// The least width of the panel, in points, as the other panels'.
  const WIDTH: f32 = 620.0;

  /// What the panel shows, for the game to fill.
  pub fn get_inspector_mut(&mut self) -> &mut DeveloperInspector {
    &mut self.inspector
  }

  /// `lines` a label each.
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

    ui.set_min_width(Self::WIDTH);

    for line in [
      inspector.answer.map(DeveloperAnswerAge::describe),
      inspector.picked.clone(),
    ]
    .into_iter()
    .flatten()
    {
      ui.label(egui::RichText::new(line).color(weak));
    }

    if let Some(absent) = &inspector.absent {
      ui.label(egui::RichText::new(absent).color(ui.visuals().warn_fg_color));
    }

    if inspector.object.is_empty() {
      return;
    }

    DeveloperSection::show(ui, "Object", true, |ui| Self::show_lines(ui, &inspector.object));
    DeveloperSection::show(ui, "Place", true, |ui| Self::show_lines(ui, &inspector.place));
    DeveloperSection::show(ui, "Relations", true, |ui| Self::show_lines(ui, &inspector.relations));
    DeveloperSection::show(ui, "Schedule", true, |ui| Self::show_lines(ui, &inspector.schedule));
    DeveloperSection::show(ui, "Concerns", true, |ui| Self::show_lines(ui, &inspector.concerns));
  }
}
