use crate::panel::graphics::developer_frame_strip::DeveloperFrameStrip;

/// How the graphics panel draws a `DeveloperFrameStrip`: the summary line over a strip of bars, a bar a frame, oldest
/// on the left, with the median and p99 drawn across it.
pub(crate) struct DeveloperFrameStripView;

impl DeveloperFrameStripView {
  /// The strip's size in points.
  const SIZE: egui::Vec2 = egui::vec2(420.0, 120.0);

  /// The least the strip's height stands for, in milliseconds: two frames at 60 Hz, so a steady frame rate does not
  /// fill it.
  const LEAST_SCALE: f32 = 1000.0 / 30.0;

  /// The size of a line's name, in points.
  const NAME_SIZE: f32 = 11.0;

  /// Draws `strip` into `ui`.
  pub(crate) fn show(ui: &mut egui::Ui, strip: &DeveloperFrameStrip) {
    let summary: &str = if strip.summary.is_empty() {
      "No frame reported yet"
    } else {
      &strip.summary
    };

    ui.label(egui::RichText::new(summary).monospace());

    let (rect, _) = ui.allocate_exact_size(Self::SIZE, egui::Sense::hover());
    let painter: &egui::Painter = ui.painter();
    let times: &[f32] = &strip.times;
    let worst: f32 = times.iter().copied().fold(0.0, f32::max);
    let scale: f32 = worst.max(Self::LEAST_SCALE);
    let width: f32 = rect.width() / times.len().max(1) as f32;

    painter.rect_filled(rect, 0.0, egui::Color32::from_black_alpha(120));

    for (index, time) in times.iter().enumerate() {
      let height: f32 = rect.height() * (time / scale).min(1.0);
      let left: f32 = rect.left() + width * index as f32;
      let color: egui::Color32 = if *time > strip.p99 {
        ui.visuals().warn_fg_color
      } else {
        egui::Color32::from_gray(170)
      };

      painter.rect_filled(
        egui::Rect::from_min_max(
          egui::pos2(left, rect.bottom() - height),
          egui::pos2(left + width.max(1.0), rect.bottom()),
        ),
        0.0,
        color,
      );
    }

    if !times.is_empty() {
      Self::draw_line(
        painter,
        rect,
        scale,
        strip.median,
        egui::Color32::from_gray(235),
        "median",
        egui::Align2::RIGHT_TOP,
      );
      Self::draw_line(
        painter,
        rect,
        scale,
        strip.p99,
        ui.visuals().warn_fg_color,
        "p99",
        egui::Align2::RIGHT_BOTTOM,
      );
    }
  }

  /// Draws a line across `rect` at `time` milliseconds of `scale`, named at its right end on the side `anchor` sets:
  /// above it for the p99, below it for the median, so the two names never cover each other; held inside the strip, so
  /// a line at its top or bottom edge names itself over the bars rather than over the summary line or the next section,
  /// on a dark backing so it reads over the light bars.
  fn draw_line(
    painter: &egui::Painter,
    rect: egui::Rect,
    scale: f32,
    time: f32,
    color: egui::Color32,
    name: &str,
    anchor: egui::Align2,
  ) {
    let y: f32 = rect.bottom() - rect.height() * (time / scale).min(1.0);
    let offset: f32 = if anchor == egui::Align2::RIGHT_TOP { 1.0 } else { -1.0 };
    let name_y: f32 = (y + offset).clamp(rect.top() + Self::NAME_SIZE, rect.bottom() - Self::NAME_SIZE);
    let galley = painter.layout_no_wrap(
      format!("{name} {time:.1} ms"),
      egui::FontId::monospace(Self::NAME_SIZE),
      color,
    );
    let named: egui::Rect = anchor.anchor_size(egui::pos2(rect.right() - 2.0, name_y), galley.size());

    painter.hline(rect.x_range(), y, egui::Stroke::new(1.0, color));
    painter.rect_filled(named.expand(1.0), 2.0, egui::Color32::from_black_alpha(200));
    painter.galley(named.min, galley, color);
  }
}
