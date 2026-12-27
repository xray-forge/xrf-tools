use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::graph::devtools_graph::DevtoolsGraph;
use crate::panel::graph::devtools_graph_edge::DevtoolsGraphEdge;
use crate::panel::graph::devtools_graph_layout::DevtoolsGraphLayout;
use crate::panel::graph::devtools_graph_node::DevtoolsGraphNode;
use crate::panel::state_machines::devtools_state_machines_panel::DevtoolsStateMachinesPanel;

/// Returns a graph of `names` with `edges` between their indices, the first node current.
fn graph(names: &[&str], edges: &[(usize, usize)]) -> DevtoolsGraph {
  DevtoolsGraph {
    nodes: names
      .iter()
      .zip(0..)
      .map(|(name, index)| DevtoolsGraphNode {
        name: String::from(*name),
        is_current: index == 0,
        is_final: false,
      })
      .collect(),
    edges: edges
      .iter()
      .zip(1..)
      .map(|((from, to), number)| DevtoolsGraphEdge {
        from: *from,
        to: *to,
        label: format!("e{number}"),
        is_open: *from == 0,
      })
      .collect(),
  }
}

#[test]
fn lays_a_graph_out_by_its_shortest_paths_whatever_leads_back() {
  // Back to the first, to itself, past a row, from a node nothing leads to, and to one that is not there.
  let graph: DevtoolsGraph = graph(
    &["offered", "placed", "done", "any state"],
    &[(0, 1), (1, 2), (1, 0), (1, 1), (0, 2), (3, 2), (0, 9)],
  );

  assert_eq!(DevtoolsGraphLayout::of(&graph).rows, [vec![0, 3], vec![1, 2]]);
  assert!(DevtoolsGraphLayout::of(&DevtoolsGraph::default()).rows.is_empty());
}

#[test]
fn draws_each_state_once_and_each_transition_by_its_number() {
  let mut panel: DevtoolsStateMachinesPanel = DevtoolsStateMachinesPanel::default();
  let shown = panel.get_state_machines_mut();

  shown.title = Some(String::from("quest: in offered for 1.0 s"));
  shown.graph = graph(&["offered", "placed"], &[(0, 1), (1, 0), (1, 1)]);

  let context: egui::Context = egui::Context::default();
  let input: egui::RawInput = egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 2000.0))),
    ..egui::RawInput::default()
  };

  context.all_styles_mut(|style| style.animation_time = 0.0);

  let mut output: egui::FullOutput = context.run_ui(input, |ui| panel.show(ui));

  output.textures_delta.clear();

  let texts: Vec<String> = output
    .shapes
    .into_iter()
    .filter_map(|clipped| match clipped.shape {
      egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
      _ => None,
    })
    .collect();

  for text in ["quest: in offered for 1.0 s", "offered", "placed", "e1", "e2", "e3"] {
    assert_eq!(
      texts.iter().filter(|painted| *painted == text).count(),
      1,
      "{text} in {texts:?}"
    );
  }
}
