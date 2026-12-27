use std::sync::Arc;

use crate::panel::graph::devtools_graph::DevtoolsGraph;
use crate::panel::graph::devtools_graph_layout::DevtoolsGraphLayout;
use crate::panel::graph::devtools_graph_node::DevtoolsGraphNode;

/// View of a `DevtoolsGraph`: nodes as boxes in rows, edges as arrows. An edge down a row is straight; any other goes
/// around on the right, so it crosses no box of its own row.
pub(crate) struct DevtoolsGraphView;

impl DevtoolsGraphView {
  const TEXT_SIZE: f32 = 12.0;

  /// Space between a box's text and its border.
  const PADDING: egui::Vec2 = egui::vec2(8.0, 5.0);

  /// Space between boxes of a row, and between rows.
  const GAP: egui::Vec2 = egui::vec2(28.0, 34.0);

  /// Distance between two edges that go around.
  const LANE: f32 = 14.0;

  const ARROW: f32 = 7.0;

  /// Draws `graph` into `ui`, or `empty` without nodes.
  pub(crate) fn show(ui: &mut egui::Ui, graph: &DevtoolsGraph, empty: &str) {
    if graph.nodes.is_empty() {
      ui.label(
        egui::RichText::new(empty)
          .monospace()
          .color(ui.visuals().weak_text_color()),
      );

      return;
    }

    let layout: DevtoolsGraphLayout = DevtoolsGraphLayout::of(graph);
    let galleys: Vec<Arc<egui::Galley>> = graph.nodes.iter().map(|node| Self::lay_out_name(ui, node)).collect();
    let (boxes, size) = Self::place(&layout, &galleys);
    // Edges that do not go down one row, each in a lane of its own right of the boxes.
    let is_around = |from: usize, to: usize| {
      boxes[to].top() <= boxes[from].bottom() || boxes[to].top() > boxes[from].bottom() + Self::GAP.y * 1.5
    };
    let edges: Vec<_> = graph
      .edges
      .iter()
      .filter(|edge| edge.from < boxes.len() && edge.to < boxes.len())
      .collect();
    let lanes: usize = edges.iter().filter(|edge| is_around(edge.from, edge.to)).count();
    let (rect, _) = ui.allocate_exact_size(
      size + egui::vec2(Self::LANE * (lanes + 1) as f32, 0.0),
      egui::Sense::hover(),
    );
    let painter: &egui::Painter = ui.painter();
    let mut lane: usize = 0;

    for edge in edges {
      let from: egui::Rect = boxes[edge.from].translate(rect.min.to_vec2());
      let to: egui::Rect = boxes[edge.to].translate(rect.min.to_vec2());
      let stroke: egui::Stroke = if edge.is_open {
        egui::Stroke::new(1.5, ui.visuals().warn_fg_color)
      } else {
        egui::Stroke::new(1.0, egui::Color32::from_gray(120))
      };
      let points: Vec<egui::Pos2> = if is_around(edge.from, edge.to) {
        lane += 1;

        let x: f32 = rect.min.x + size.x + Self::LANE * lane as f32;
        // Apart by the lane, so that edges of one box do not lie over each other.
        let (out, into) = (from.bottom() - 5.0, to.top() + 5.0);

        vec![
          egui::pos2(from.right(), out),
          egui::pos2(x, out),
          egui::pos2(x, into),
          egui::pos2(to.right(), into),
        ]
      } else {
        vec![from.center_bottom(), to.center_top()]
      };

      Self::draw_arrow(painter, &points, stroke);
      Self::draw_label(painter, points[0].lerp(points[1], 0.5), &edge.label, stroke.color);
    }

    for (node, (place, galley)) in graph.nodes.iter().zip(boxes.iter().zip(galleys)) {
      Self::draw_node(ui, node, place.translate(rect.min.to_vec2()), galley);
    }
  }

  fn lay_out_name(ui: &egui::Ui, node: &DevtoolsGraphNode) -> Arc<egui::Galley> {
    let color: egui::Color32 = if node.is_current {
      egui::Color32::BLACK
    } else {
      ui.visuals().text_color()
    };

    ui.painter()
      .layout_no_wrap(node.name.clone(), egui::FontId::monospace(Self::TEXT_SIZE), color)
  }

  /// Returns the box of each node from the corner of the graph, rows centred, and the size of them all.
  fn place(layout: &DevtoolsGraphLayout, galleys: &[Arc<egui::Galley>]) -> (Vec<egui::Rect>, egui::Vec2) {
    let measure = |node: usize| galleys[node].size() + Self::PADDING * 2.0;
    let widths: Vec<f32> = layout
      .rows
      .iter()
      .map(|row| row.iter().map(|node| measure(*node).x + Self::GAP.x).sum::<f32>() - Self::GAP.x)
      .collect();
    let width: f32 = widths.iter().copied().fold(0.0, f32::max);
    let mut boxes: Vec<egui::Rect> = vec![egui::Rect::ZERO; galleys.len()];
    let mut bottom: f32 = 0.0;

    for (index, (row, row_width)) in layout.rows.iter().zip(widths).enumerate() {
      let top: f32 = if index == 0 { 0.0 } else { bottom + Self::GAP.y };
      let mut left: f32 = (width - row_width) / 2.0;

      for node in row {
        boxes[*node] = egui::Rect::from_min_size(egui::pos2(left, top), measure(*node));
        left = boxes[*node].right() + Self::GAP.x;
        bottom = bottom.max(boxes[*node].bottom());
      }
    }

    (boxes, egui::vec2(width, bottom))
  }

  fn draw_node(ui: &egui::Ui, node: &DevtoolsGraphNode, place: egui::Rect, galley: Arc<egui::Galley>) {
    let painter: &egui::Painter = ui.painter();
    let border: egui::Stroke = egui::Stroke::new(1.0, egui::Color32::from_gray(170));
    let fill: egui::Color32 = if node.is_current {
      ui.visuals().warn_fg_color
    } else {
      egui::Color32::from_gray(40)
    };

    painter.rect(place, 3.0, fill, border, egui::StrokeKind::Inside);

    if node.is_final {
      painter.rect_stroke(place.shrink(2.5), 2.0, border, egui::StrokeKind::Inside);
    }

    painter.galley(place.min + Self::PADDING, galley, ui.visuals().text_color());
  }

  /// Draws a line through `points` with an arrow head at the last.
  fn draw_arrow(painter: &egui::Painter, points: &[egui::Pos2], stroke: egui::Stroke) {
    for pair in points.windows(2) {
      painter.line_segment([pair[0], pair[1]], stroke);
    }

    if let [.., before, end] = points {
      let back: egui::Vec2 = (*before - *end).normalized() * Self::ARROW;
      let side: egui::Vec2 = back.rot90() * 0.5;

      painter.add(egui::Shape::convex_polygon(
        vec![*end, *end + back + side, *end + back - side],
        stroke.color,
        egui::Stroke::NONE,
      ));
    }
  }

  /// Draws `label` over the edge at `at`.
  fn draw_label(painter: &egui::Painter, at: egui::Pos2, label: &str, color: egui::Color32) {
    let galley: Arc<egui::Galley> =
      painter.layout_no_wrap(label.to_owned(), egui::FontId::monospace(Self::TEXT_SIZE - 1.0), color);
    let place: egui::Rect = egui::Align2::CENTER_CENTER.anchor_size(at, galley.size());

    painter.rect_filled(place.expand(1.0), 2.0, egui::Color32::from_black_alpha(200));
    painter.galley(place.min, galley, color);
  }
}
