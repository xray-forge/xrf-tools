use egui::epaint::{Primitive, Vertex};

use crate::hud::ui_hud::UiHud;
use crate::hud::ui_hud_view::UiHudView;

/// The view's size in points, at one pixel a point.
pub(crate) const VIEW: egui::Vec2 = egui::vec2(1280.0, 720.0);

/// The vertices `hud` paints over the view in a host's second build, a new area painting nothing in its first.
pub(crate) fn paint(hud: &UiHud) -> Vec<Vertex> {
  let context: egui::Context = egui::Context::default();
  let input = || egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEW)),
    ..egui::RawInput::default()
  };

  // No renderer takes the font texture here.
  context
    .run_ui(input(), |ui| UiHudView::show(ui, hud, None))
    .textures_delta
    .clear();

  let mut output: egui::FullOutput = context.run_ui(input(), |ui| UiHudView::show(ui, hud, None));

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

/// The positions of `vertices` painted in a colour `is_kept` takes.
pub(crate) fn find(vertices: &[Vertex], is_kept: impl Fn(egui::Color32) -> bool) -> Vec<egui::Pos2> {
  vertices
    .iter()
    .filter(|vertex| is_kept(vertex.color))
    .map(|vertex| vertex.pos)
    .collect()
}
