use egui::epaint::{Primitive, Vertex};

use crate::hud::ui_hud::UiHud;
use crate::hud::ui_hud_view::UiHudView;

/// Size of the view in points, at one pixel a point.
pub(crate) const VIEW: egui::Vec2 = egui::vec2(1280.0, 720.0);

/// Returns the vertices `hud` paints in the second build, since a new area paints nothing in its first.
pub(crate) fn paint(hud: &UiHud) -> Vec<Vertex> {
  paint_with(|ui| UiHudView::show(ui, hud, None))
}

/// Returns the vertices `show` paints in the second build, since a new area paints nothing in its first.
pub(crate) fn paint_with(mut show: impl FnMut(&egui::Ui)) -> Vec<Vertex> {
  let context: egui::Context = egui::Context::default();
  let input = || egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEW)),
    ..egui::RawInput::default()
  };

  // No renderer takes the font texture here.
  context.run_ui(input(), |ui| show(ui)).textures_delta.clear();

  let mut output: egui::FullOutput = context.run_ui(input(), |ui| show(ui));

  output.textures_delta.clear();

  context
    .tessellate(output.shapes, output.pixels_per_point)
    .into_iter()
    .filter_map(|clipped| match clipped.primitive {
      Primitive::Mesh(mesh) => Some(mesh.vertices),
      _ => None,
    })
    .flatten()
    .collect()
}

/// Returns the positions of the `vertices` whose colour `is_kept` accepts.
pub(crate) fn find(vertices: &[Vertex], is_kept: impl Fn(egui::Color32) -> bool) -> Vec<egui::Pos2> {
  vertices
    .iter()
    .filter(|vertex| is_kept(vertex.color))
    .map(|vertex| vertex.pos)
    .collect()
}

/// Returns the answer of `show` in the build where the button labelled `label` is clicked.
///
/// Three builds lay it out first, since a new window is sized in its first and moves to its anchor in its second. The
/// button is found in egui's accessibility tree, then hovered, pressed and released at its centre.
pub(crate) fn click<A>(show: impl Fn(&egui::Ui) -> Vec<A>, label: &str) -> Vec<A> {
  let context: egui::Context = egui::Context::default();
  let run = |events: Vec<egui::Event>| {
    let mut actions: Vec<A> = Vec::new();
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEW)),
      events,
      ..egui::RawInput::default()
    };
    let mut output: egui::FullOutput = context.run_ui(input, |ui| actions.extend(show(ui)));

    // No renderer takes the font texture here.
    output.textures_delta.clear();

    (actions, output)
  };
  let button = |pressed: bool, at: egui::Pos2| egui::Event::PointerButton {
    pos: at,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::default(),
  };

  context.enable_accesskit();
  run(Vec::new());
  run(Vec::new());

  let (_, output) = run(Vec::new());
  let at: egui::Pos2 = find_button(&output, label).unwrap_or_else(|| panic!("no button labelled {label}"));

  run(vec![egui::Event::PointerMoved(at)]);
  run(vec![button(true, at)]);

  run(vec![button(false, at)]).0
}

/// Returns the centre of the button labelled `label` that `show` draws in `view` points, once laid out as [`click`]
/// does.
pub(crate) fn place<A>(view: egui::Vec2, show: impl Fn(&egui::Ui) -> Vec<A>, label: &str) -> egui::Pos2 {
  let context: egui::Context = egui::Context::default();
  let run = || {
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, view)),
      ..egui::RawInput::default()
    };
    let mut output: egui::FullOutput = context.run_ui(input, |ui| drop(show(ui)));

    // No renderer takes the font texture here.
    output.textures_delta.clear();

    output
  };

  context.enable_accesskit();
  run();
  run();

  find_button(&run(), label).unwrap_or_else(|| panic!("no button labelled {label}"))
}

/// Lists the labels of the buttons a build shows, in no order.
pub(crate) fn list_buttons<A>(show: impl Fn(&egui::Ui) -> Vec<A>) -> Vec<String> {
  list_nodes(show, egui::Role::Button)
}

/// Lists the texts of the labels a build shows, in no order.
pub(crate) fn list_labels<A>(show: impl Fn(&egui::Ui) -> Vec<A>) -> Vec<String> {
  list_nodes(show, egui::Role::Label)
}

/// Lists the labels of the nodes of `role` a build shows, in no order.
fn list_nodes<A>(show: impl Fn(&egui::Ui) -> Vec<A>, role: egui::Role) -> Vec<String> {
  let context: egui::Context = egui::Context::default();
  let input = || egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEW)),
    ..egui::RawInput::default()
  };

  context.enable_accesskit();
  context.run_ui(input(), |ui| drop(show(ui))).textures_delta.clear();

  let mut output: egui::FullOutput = context.run_ui(input(), |ui| drop(show(ui)));

  output.textures_delta.clear();
  output
    .platform_output
    .accesskit_update
    .map(|update| {
      update
        .nodes
        .into_iter()
        .filter(|(_, node)| node.role() == role)
        .filter_map(|(_, node)| node.label().or_else(|| node.value()).map(String::from))
        .collect()
    })
    .unwrap_or_default()
}

/// Returns the centre of the button labelled `label` in the accessibility tree of `output`.
fn find_button(output: &egui::FullOutput, label: &str) -> Option<egui::Pos2> {
  let update: &egui::accesskit::TreeUpdate = output.platform_output.accesskit_update.as_ref()?;
  let bounds: egui::accesskit::Rect = update
    .nodes
    .iter()
    .find(|(_, node)| node.role() == egui::Role::Button && node.label() == Some(label))?
    .1
    .bounds()?;

  Some(egui::pos2(
    f64::midpoint(bounds.x0, bounds.x1) as f32,
    f64::midpoint(bounds.y0, bounds.y1) as f32,
  ))
}
