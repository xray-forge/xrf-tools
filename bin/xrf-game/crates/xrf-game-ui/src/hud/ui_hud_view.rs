use crate::hud::ui_crosshair::UiCrosshair;
use crate::hud::ui_hud::UiHud;

/// Paints a [`UiHud`] into a lent `egui::Ui`, under whatever else its host paints; clicks pass through it.
pub struct UiHudView;

impl UiHudView {
  /// Readout text size in points, larger than a tool's readouts so it reads at a glance.
  const READOUT_SIZE: f32 = 18.0;

  /// Bar size in points.
  const BAR_SIZE: egui::Vec2 = egui::vec2(160.0, 8.0);

  /// Paints `hud` over `ui`: its readout bottom right above `below`, what the host keeps there when it keeps any, its
  /// condition bottom left and its quick slots bottom centre.
  pub fn show(ui: &egui::Ui, hud: &UiHud, below: Option<egui::Rect>) {
    if let Some(crosshair) = hud.crosshair {
      Self::show_crosshair(ui, crosshair);
    }

    if !hud.readout.is_empty() {
      Self::show_readout(ui, hud, below);
    }

    if !hud.bars.is_empty() || !hud.effects.is_empty() {
      Self::show_condition(ui, hud);
    }

    if !hud.quick.is_empty() {
      Self::show_quick(ui, hud);
    }
  }

  /// Paints the readout lines bottom right, above `below`.
  fn show_readout(ui: &egui::Ui, hud: &UiHud, below: Option<egui::Rect>) {
    let screen: egui::Rect = ui.ctx().content_rect();
    let bottom: f32 = below.map_or(screen.bottom(), |below| below.top()) - 8.0;

    egui::Area::new(egui::Id::unique("ui_hud_readout"))
      .order(egui::Order::Background)
      .pivot(egui::Align2::RIGHT_BOTTOM)
      .fixed_pos(egui::pos2(screen.right() - 8.0, bottom))
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
          for line in &hud.readout {
            ui.add(
              egui::Label::new(
                egui::RichText::new(line)
                  .monospace()
                  .size(Self::READOUT_SIZE)
                  .color(egui::Color32::from_gray(230)),
              )
              .extend(),
            );
          }
        });
      });
  }

  /// Paints the lasting effects bottom left, one a line, over the condition bars, each a name, its fill and its mark.
  fn show_condition(ui: &egui::Ui, hud: &UiHud) {
    let screen: egui::Rect = ui.ctx().content_rect();
    let text = |text: &str, color: egui::Color32| {
      egui::Label::new(
        egui::RichText::new(text)
          .monospace()
          .size(Self::READOUT_SIZE * 0.75)
          .color(color),
      )
      .extend()
    };

    egui::Area::new(egui::Id::unique("ui_hud_condition"))
      .order(egui::Order::Background)
      .pivot(egui::Align2::LEFT_BOTTOM)
      .fixed_pos(egui::pos2(screen.left() + 8.0, screen.bottom() - 8.0))
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        for effect in &hud.effects {
          ui.add(text(effect, egui::Color32::from_gray(200)));
        }

        for bar in &hud.bars {
          ui.horizontal(|ui| {
            let [red, green, blue, alpha] = bar.color;
            let (rect, _): (egui::Rect, egui::Response) = ui.allocate_exact_size(Self::BAR_SIZE, egui::Sense::hover());
            let filled: egui::Rect = egui::Rect::from_min_size(
              rect.min,
              egui::vec2(rect.width() * bar.share.clamp(0.0, 1.0), rect.height()),
            );

            ui.painter()
              .rect_filled(rect, 1.0, egui::Color32::from_black_alpha(140));
            ui.painter().rect_filled(
              filled,
              1.0,
              egui::Color32::from_rgba_unmultiplied(red, green, blue, alpha),
            );
            ui.add(text(&bar.name, egui::Color32::from_gray(230)));

            if let Some(mark) = &bar.mark {
              ui.add(text(mark, egui::Color32::from_rgb(230, 70, 60)));
            }
          });
        }
      });
  }

  /// Paints the quick slots in a row bottom centre, each a framed cell of its text, as X-Ray's HUD lays its quick slot
  /// cells out under the view.
  fn show_quick(ui: &egui::Ui, hud: &UiHud) {
    let screen: egui::Rect = ui.ctx().content_rect();

    egui::Area::new(egui::Id::unique("ui_hud_quick"))
      .order(egui::Order::Background)
      .pivot(egui::Align2::CENTER_BOTTOM)
      .fixed_pos(egui::pos2(screen.center().x, screen.bottom() - 8.0))
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        ui.horizontal(|ui| {
          for cell in &hud.quick {
            egui::Frame::new()
              .fill(egui::Color32::from_black_alpha(140))
              .corner_radius(2.0)
              .inner_margin(egui::Margin::symmetric(6, 3))
              .show(ui, |ui| {
                ui.add(
                  egui::Label::new(
                    egui::RichText::new(cell)
                      .monospace()
                      .size(Self::READOUT_SIZE * 0.75)
                      .color(egui::Color32::from_gray(230)),
                  )
                  .extend(),
                );
              });
          }
        });
      });
  }

  /// Paints `crosshair` at the screen's centre in one-pixel lines, as `CHUDCrosshair::OnRender` draws its line list:
  /// arms below, above, right and left of the centre, then the dot, a pixel wide.
  fn show_crosshair(ui: &egui::Ui, crosshair: UiCrosshair) {
    let screen: egui::Rect = ui.ctx().content_rect();
    let pixel: f32 = 1.0 / ui.ctx().pixels_per_point();
    let [red, green, blue, alpha] = crosshair.color;
    let stroke: egui::Stroke = egui::Stroke::new(pixel, egui::Color32::from_rgba_unmultiplied(red, green, blue, alpha));
    let center: egui::Pos2 = screen.center();
    let inner: f32 = crosshair.radius * screen.width();
    let outer: f32 = inner + crosshair.length * screen.width();
    let painter: &egui::Painter = ui.painter();

    for direction in [egui::Vec2::DOWN, egui::Vec2::UP, egui::Vec2::RIGHT, egui::Vec2::LEFT] {
      painter.line_segment([center + direction * inner, center + direction * outer], stroke);
    }

    painter.line_segment(
      [
        center - egui::vec2(pixel / 2.0, 0.0),
        center + egui::vec2(pixel / 2.0, 0.0),
      ],
      stroke,
    );
  }
}
