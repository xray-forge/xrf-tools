use std::f32::consts::{FRAC_PI_2, PI};

/// Small button that resets one value, drawn as an open ring with an arrowhead. It is painted, since the tools' fonts
/// have no such glyph.
pub(crate) struct DevtoolsResetButton<'a> {
  /// Effect of a click, used as the tooltip and as the button's name.
  pub label: &'a str,
}

impl DevtoolsResetButton<'_> {
  /// Points of the ring's line.
  pub(crate) const RING_POINTS: usize = 25;

  /// Angle of the ring drawn, clockwise from its top; the arrowhead points into the gap.
  const RING_TURN: f32 = PI * 1.6;

  /// Radius of the ring and half height of its arrowhead, as shares of the button's side.
  const RING_RADIUS: f32 = 0.3;
  const HEAD: f32 = 0.18;

  const STROKE: f32 = 1.5;

  /// Paints the ring and the arrowhead at its top in `rect`.
  fn paint(painter: &egui::Painter, rect: egui::Rect, color: egui::Color32) {
    let radius: f32 = rect.width() * Self::RING_RADIUS;
    let head: f32 = rect.width() * Self::HEAD;
    let top: egui::Pos2 = rect.center() - egui::vec2(0.0, radius);
    let ring: Vec<egui::Pos2> = (0..Self::RING_POINTS)
      .map(|point| {
        let turn: f32 = Self::RING_TURN * point as f32 / (Self::RING_POINTS - 1) as f32;

        rect.center() + egui::Vec2::angled(turn - FRAC_PI_2) * radius
      })
      .collect();

    painter.add(egui::Shape::line(ring, egui::Stroke::new(Self::STROKE, color)));
    painter.add(egui::Shape::convex_polygon(
      vec![
        top - egui::vec2(0.0, head),
        top + egui::vec2(0.0, head),
        top - egui::vec2(head * 1.2, 0.0),
      ],
      color,
      egui::Stroke::NONE,
    ));
  }
}

impl egui::Widget for DevtoolsResetButton<'_> {
  fn ui(self, ui: &mut egui::Ui) -> egui::Response {
    let side: f32 = ui.spacing().icon_width;
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(side), egui::Sense::click());

    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), self.label));

    if ui.is_rect_visible(rect) {
      let visuals: &egui::style::WidgetVisuals = ui.style().interact(&response);

      if response.hovered() {
        ui.painter()
          .rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
      }

      Self::paint(ui.painter(), rect, visuals.fg_stroke.color);
    }

    response.on_hover_text(self.label)
  }
}
