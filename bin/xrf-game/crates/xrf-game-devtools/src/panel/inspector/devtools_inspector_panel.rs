use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::inspector::devtools_inspector::DevtoolsInspector;

/// Inspector panel, drawn from a `DevtoolsInspector`: the read's age and the last pick, then folding sections, open at
/// first, for identity, placement, relations, schedule, concern tables, health, hits, a weapon's attacks, a
/// projectile's flight, a loose item's fall, effects, worn items, attributes and memory.
#[derive(Debug, Default)]
pub struct DevtoolsInspectorPanel {
  inspector: DevtoolsInspector,
}

impl DevtoolsInspectorPanel {
  /// Returns the panel data for the game to fill.
  pub fn get_inspector_mut(&mut self) -> &mut DevtoolsInspector {
    &mut self.inspector
  }

  /// Draws one label per line.
  fn show_lines(ui: &mut egui::Ui, lines: &[String]) {
    for line in lines {
      ui.add(egui::Label::new(line.as_str()).extend());
    }
  }
}

impl DevtoolsPanel for DevtoolsInspectorPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Inspector
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let inspector: &DevtoolsInspector = &self.inspector;
    let weak: egui::Color32 = ui.visuals().weak_text_color();

    for line in [
      inspector.answer.map(DevtoolsAnswerAge::describe),
      inspector.picked.clone(),
    ]
    .into_iter()
    .flatten()
    {
      ui.add(egui::Label::new(egui::RichText::new(line).color(weak)).extend());
    }

    // Wrapped to the panel's width, so that a long reason does not widen it.
    if let Some(absent) = &inspector.absent {
      ui.add(egui::Label::new(egui::RichText::new(absent).color(ui.visuals().warn_fg_color)).wrap());
    }

    if inspector.object.is_empty() {
      return;
    }

    DevtoolsSection::show(ui, "Object", true, |ui| Self::show_lines(ui, &inspector.object));
    DevtoolsSection::show(ui, "Place", true, |ui| Self::show_lines(ui, &inspector.place));
    DevtoolsSection::show(ui, "Relations", true, |ui| Self::show_lines(ui, &inspector.relations));
    DevtoolsSection::show(ui, "Schedule", true, |ui| Self::show_lines(ui, &inspector.schedule));
    DevtoolsSection::show(ui, "Concerns", true, |ui| Self::show_lines(ui, &inspector.concerns));

    if !inspector.health.is_empty() {
      DevtoolsSection::show(ui, "Health", true, |ui| Self::show_lines(ui, &inspector.health));
    }

    if !inspector.hits.is_empty() {
      DevtoolsSection::show(ui, "Hits", true, |ui| Self::show_lines(ui, &inspector.hits));
    }

    if !inspector.weapon.is_empty() {
      DevtoolsSection::show(ui, "Weapon", true, |ui| Self::show_lines(ui, &inspector.weapon));
    }

    if !inspector.projectile.is_empty() {
      DevtoolsSection::show(ui, "Projectile", true, |ui| {
        Self::show_lines(ui, &inspector.projectile);
      });
    }

    if !inspector.fall.is_empty() {
      DevtoolsSection::show(ui, "Fall", true, |ui| Self::show_lines(ui, &inspector.fall));
    }

    if !inspector.effects.is_empty() {
      DevtoolsSection::show(ui, "Effects", true, |ui| Self::show_lines(ui, &inspector.effects));
    }

    if !inspector.worn.is_empty() {
      DevtoolsSection::show(ui, "Worn", true, |ui| Self::show_lines(ui, &inspector.worn));
    }

    if !inspector.attributes.is_empty() {
      DevtoolsSection::show(ui, "Attributes", true, |ui| {
        Self::show_lines(ui, &inspector.attributes);
      });
    }

    if !inspector.memory.is_empty() {
      DevtoolsSection::show(ui, "Memory", true, |ui| Self::show_lines(ui, &inspector.memory));
    }
  }
}
