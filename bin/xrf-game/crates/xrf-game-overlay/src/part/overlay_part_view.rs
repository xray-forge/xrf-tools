use crate::part::overlay_loading::OverlayLoading;
use crate::part::overlay_toast::OverlayToast;

/// Painter of the host's parts: the loading view, the notice, the paused banner and the toast.
pub(crate) struct OverlayPartView;

impl OverlayPartView {
  /// Text of the paused banner.
  const PAUSED: &'static str = "PAUSED";

  /// Paints `loading` over all of `ui`: an opaque backing, the title, a progress bar and the detail line.
  ///
  /// The image at URI `image`, if any, is fitted above the centre, as X-Ray shows its level logo.
  pub(crate) fn show_loading(ui: &egui::Ui, loading: &OverlayLoading, image: Option<&str>) {
    let screen: egui::Rect = ui.ctx().content_rect();
    let painter: &egui::Painter = ui.painter();

    painter.rect_filled(screen, 0.0, egui::Color32::from_gray(10));

    // The text sits in the lower part of the screen under an image, or in the middle without one.
    let texture: Option<egui::load::SizedTexture> = image.and_then(|uri| {
      match ui
        .ctx()
        .try_load_texture(uri, egui::TextureOptions::LINEAR, egui::SizeHint::default())
      {
        Ok(egui::load::TexturePoll::Ready { texture }) => Some(texture),
        _ => None,
      }
    });
    let center: egui::Pos2 = match texture {
      Some(texture) => {
        let size: egui::Vec2 = texture.size;
        let room: egui::Vec2 = egui::vec2(screen.width() * 0.8, screen.height() * 0.62);
        let scale: f32 = (room.x / size.x).min(room.y / size.y);
        let shown: egui::Rect = egui::Rect::from_center_size(
          egui::pos2(screen.center().x, screen.top() + screen.height() * 0.38),
          size * scale,
        );

        painter.image(
          texture.id,
          shown,
          egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
          egui::Color32::WHITE,
        );

        egui::pos2(screen.center().x, screen.top() + screen.height() * 0.8)
      }
      None => screen.center(),
    };
    let bar: egui::Rect = egui::Rect::from_center_size(center, egui::vec2(screen.width() * 0.4, 6.0));

    painter.text(
      center - egui::vec2(0.0, 24.0),
      egui::Align2::CENTER_BOTTOM,
      &loading.title,
      egui::FontId::proportional(28.0),
      egui::Color32::from_gray(225),
    );
    painter.rect_filled(bar, 3.0, egui::Color32::from_gray(45));
    painter.rect_filled(
      egui::Rect::from_min_size(
        bar.min,
        egui::vec2(bar.width() * loading.progress.clamp(0.0, 1.0), bar.height()),
      ),
      3.0,
      egui::Color32::from_gray(200),
    );
    painter.text(
      center + egui::vec2(0.0, 20.0),
      egui::Align2::CENTER_TOP,
      &loading.detail,
      egui::FontId::monospace(14.0),
      egui::Color32::from_gray(140),
    );
  }

  /// Draws `toast` at the bottom centre of `free` over the panels, in the error colour for a failure; clicks pass
  /// through.
  pub(crate) fn show_toast(ui: &mut egui::Ui, free: egui::Rect, toast: &OverlayToast) {
    let color: egui::Color32 = if toast.is_failed {
      ui.visuals().error_fg_color
    } else {
      egui::Color32::from_gray(220)
    };

    egui::Area::new(egui::Id::unique("overlay_toast"))
      .order(egui::Order::Foreground)
      .pivot(egui::Align2::CENTER_BOTTOM)
      .fixed_pos(egui::pos2(free.center().x, free.bottom() - 8.0))
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(220))
          .inner_margin(8.0)
          .corner_radius(3.0)
          .show(ui, |ui| {
            ui.add(egui::Label::new(egui::RichText::new(&toast.line).monospace().color(color)).extend());
          });
      });
  }

  /// Draws `notice` at the top right of `free` in the warning colour, wrapped beside the `top_left` corner, and returns
  /// its rect.
  ///
  /// It sits above floating panels, so it is never hidden; clicks pass through.
  pub(crate) fn show_notice(
    ui: &mut egui::Ui,
    free: egui::Rect,
    top_left: Option<egui::Rect>,
    notice: &str,
  ) -> egui::Rect {
    let left: f32 = top_left.map_or(free.left(), |corner| corner.right()) + 8.0;
    // The width includes the backing's margin.
    let width: f32 = (free.right() - 8.0 - left).max(0.0);
    let color: egui::Color32 = ui.visuals().warn_fg_color;

    egui::Area::new(egui::Id::unique("overlay_notice"))
      .order(egui::Order::Foreground)
      .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-8.0, free.top() + 8.0))
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        ui.set_max_width(width);

        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(220))
          .inner_margin(6.0)
          .corner_radius(3.0)
          .show(ui, |ui| {
            ui.add(egui::Label::new(egui::RichText::new(notice).monospace().color(color)).wrap());
          });
      })
      .response
      .rect
  }

  /// Draws the paused banner centred on the screen above floating panels and returns its rect; clicks pass through.
  pub(crate) fn show_pause(ui: &mut egui::Ui) -> egui::Rect {
    egui::Area::new(egui::Id::unique("overlay_pause"))
      .order(egui::Order::Foreground)
      .pivot(egui::Align2::CENTER_CENTER)
      .fixed_pos(ui.ctx().content_rect().center())
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(220))
          .inner_margin(egui::Margin::symmetric(12, 6))
          .corner_radius(3.0)
          .show(ui, |ui| {
            ui.add(
              egui::Label::new(
                egui::RichText::new(Self::PAUSED)
                  .monospace()
                  .strong()
                  .color(egui::Color32::from_gray(230)),
              )
              .extend(),
            );
          });
      })
      .response
      .rect
  }
}
