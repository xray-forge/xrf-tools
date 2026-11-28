use crate::panel::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;

/// The frame panel: the view's recent frame times as a strip of bars, a bar a frame, oldest on the left, under the
/// summary line, with the median and p99 drawn across it.
#[derive(Debug, Default)]
pub struct DeveloperFramePanel {
  strip: DeveloperFrameStrip,
}

impl DeveloperFramePanel {
  /// The strip's size in points.
  const SIZE: egui::Vec2 = egui::vec2(420.0, 120.0);

  /// The least the strip's height stands for, in milliseconds: two frames at 60 Hz, so a steady frame rate does not
  /// fill it.
  const LEAST_SCALE: f32 = 1000.0 / 30.0;

  /// Shows `strip` from the next build.
  pub fn set_strip(&mut self, strip: DeveloperFrameStrip) {
    self.strip = strip;
  }

  /// Draws a line across `rect` at `time` milliseconds of `scale`, named at its right end on the side `anchor` sets:
  /// above it for the p99, below it for the median, so the two names never cover each other.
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

    painter.hline(rect.x_range(), y, egui::Stroke::new(1.0, color));
    painter.text(
      egui::pos2(rect.right() - 2.0, y + offset),
      anchor,
      format!("{name} {time:.1} ms"),
      egui::FontId::monospace(11.0),
      color,
    );
  }
}

impl DeveloperPanel for DeveloperFramePanel {
  fn get_kind(&self) -> DeveloperPanelKind {
    DeveloperPanelKind::Frame
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let summary: &str = if self.strip.summary.is_empty() {
      "No frame reported yet"
    } else {
      &self.strip.summary
    };

    ui.label(egui::RichText::new(summary).monospace());

    let (rect, _) = ui.allocate_exact_size(Self::SIZE, egui::Sense::hover());
    let painter: &egui::Painter = ui.painter();
    let times: &[f32] = &self.strip.times;
    let worst: f32 = times.iter().copied().fold(0.0, f32::max);
    let scale: f32 = worst.max(Self::LEAST_SCALE);
    let width: f32 = rect.width() / times.len().max(1) as f32;

    painter.rect_filled(rect, 0.0, egui::Color32::from_black_alpha(120));

    for (index, time) in times.iter().enumerate() {
      let height: f32 = rect.height() * (time / scale).min(1.0);
      let left: f32 = rect.left() + width * index as f32;
      let color: egui::Color32 = if *time > self.strip.p99 {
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
        self.strip.median,
        egui::Color32::from_gray(235),
        "median",
        egui::Align2::RIGHT_TOP,
      );
      Self::draw_line(
        painter,
        rect,
        scale,
        self.strip.p99,
        ui.visuals().warn_fg_color,
        "p99",
        egui::Align2::RIGHT_BOTTOM,
      );
    }
  }
}
