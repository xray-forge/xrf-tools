use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::graph::devtools_graph_view::DevtoolsGraphView;
use crate::panel::state_machines::devtools_state_machines::DevtoolsStateMachines;
use crate::panel::table::devtools_table_view::DevtoolsTableView;

/// State machine panel, drawn from a `DevtoolsStateMachines`: the read's age, the list, and the graph and transitions
/// of the one whose row was clicked.
#[derive(Debug, Default)]
pub struct DevtoolsStateMachinesPanel {
  state_machines: DevtoolsStateMachines,
}

impl DevtoolsStateMachinesPanel {
  /// Returns the panel data for the game to fill.
  pub fn get_state_machines_mut(&mut self) -> &mut DevtoolsStateMachines {
    &mut self.state_machines
  }
}

impl DevtoolsPanel for DevtoolsStateMachinesPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::StateMachines
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let state_machines: &DevtoolsStateMachines = &self.state_machines;
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let mut picked: Option<usize> = None;

    ui.label(egui::RichText::new(state_machines.answer.describe()).color(weak));

    DevtoolsSection::show(ui, "List", true, |ui| {
      picked = DevtoolsTableView::show_clickable(ui, &state_machines.list, "The game has no state machine");
    });

    if let Some(title) = &state_machines.title {
      ui.add(egui::Label::new(title.as_str()).extend());

      DevtoolsSection::show(ui, "Graph", true, |ui| {
        DevtoolsGraphView::show(ui, &state_machines.graph, "Nothing to draw");
      });

      if !state_machines.objectives.is_empty() {
        DevtoolsSection::show(ui, "Objectives", true, |ui| {
          DevtoolsTableView::show(ui, &state_machines.objectives, "");
        });
      }

      if !state_machines.missing.is_empty() {
        DevtoolsSection::show(ui, "Waits for", true, |ui| {
          DevtoolsTableView::show(ui, &state_machines.missing, "");
        });
      }

      DevtoolsSection::show(ui, "Transitions", true, |ui| {
        DevtoolsTableView::show(ui, &state_machines.transitions, "No transition");
      });
    }

    if let Some(row) = picked {
      self.state_machines.pick(row);
    }
  }
}
