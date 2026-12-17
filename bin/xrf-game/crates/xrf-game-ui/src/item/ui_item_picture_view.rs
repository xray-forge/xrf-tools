use crate::item::ui_item_picture::UiItemPicture;

/// Paints a [`UiItemPicture`] at a size set by its cells, never by its pixels, so a sharper source draws the same size.
pub struct UiItemPictureView;

impl UiItemPictureView {
  /// Points a picture's grid cell is drawn at, before a picture too big for its room is scaled down.
  pub const CELL: f32 = 24.0;

  /// The pixels a cell is drawn over on a screen of `scale` pixels a point: the most a picture can show.
  pub fn get_density(scale: f32) -> u32 {
    (Self::CELL * scale).ceil() as u32
  }

  /// The size `picture` is drawn at with cells of `cell` points, scaled down to fit `room` and keep its shape.
  pub fn get_size(picture: &UiItemPicture, cell: f32, room: egui::Vec2) -> egui::Vec2 {
    let size: egui::Vec2 = egui::vec2(picture.cells[0] as f32, picture.cells[1] as f32) * cell;

    if size.x <= 0.0 || size.y <= 0.0 {
      return egui::Vec2::ZERO;
    }

    size * (room.x / size.x).min(room.y / size.y).min(1.0)
  }

  /// Paints `picture` centred in `room`, its cells `cell` points each, or its outline while it has no image.
  pub fn show(ui: &mut egui::Ui, picture: &UiItemPicture, cell: f32, room: egui::Vec2) -> egui::Response {
    let size: egui::Vec2 = Self::get_size(picture, cell, room);

    ui.allocate_ui_with_layout(
      room,
      egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
      |ui| match &picture.uri {
        Some(uri) => ui.add(
          egui::Image::new(uri.as_str())
            .fit_to_exact_size(size)
            .show_loading_spinner(false),
        ),
        None => {
          let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());

          ui.painter().rect_stroke(
            rect,
            2.0,
            egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
            egui::StrokeKind::Inside,
          );

          response
        }
      },
    )
    .inner
  }
}
