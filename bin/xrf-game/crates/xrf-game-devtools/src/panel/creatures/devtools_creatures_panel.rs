use crate::panel::creatures::devtools_creatures::DevtoolsCreatures;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::table::devtools_table_view::DevtoolsTableView;

/// A panel listing creatures, as those sent somewhere or those off their feet: read freshness, then collapsible
/// sections for the summary and the creatures nearest the player, both open initially. Clicking a row requests
/// inspecting its creature. It draws a game-filled `DevtoolsCreatures` and holds no state.
#[derive(Debug)]
pub struct DevtoolsCreaturesPanel {
  kind: DevtoolsPanelKind,
  /// What it says in place of a table without rows.
  empty: &'static str,
  creatures: DevtoolsCreatures,
}

impl DevtoolsCreaturesPanel {
  /// Creates the panel of `kind`, saying `empty` while it lists none.
  pub fn new(kind: DevtoolsPanelKind, empty: &'static str) -> Self {
    Self {
      kind,
      empty,
      creatures: DevtoolsCreatures::default(),
    }
  }

  /// Returns the panel data for the game to fill.
  pub fn get_creatures_mut(&mut self) -> &mut DevtoolsCreatures {
    &mut self.creatures
  }
}

impl DevtoolsPanel for DevtoolsCreaturesPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    self.kind
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let creatures: &DevtoolsCreatures = &self.creatures;
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let mut asked: Option<usize> = None;

    ui.label(egui::RichText::new(creatures.answer.describe()).color(weak));

    DevtoolsSection::show(ui, "Summary", true, |ui| {
      for line in &creatures.summary {
        ui.add(egui::Label::new(line.as_str()).extend());
      }
    });
    DevtoolsSection::show(ui, "Creatures nearest", true, |ui| {
      asked = DevtoolsTableView::show_clickable(ui, &creatures.nearest, self.empty);
    });

    if let Some(row) = asked {
      self.creatures.ask(row);
    }
  }
}
