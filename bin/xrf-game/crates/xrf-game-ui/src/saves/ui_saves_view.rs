use crate::saves::ui_saves::UiSaves;
use crate::saves::ui_saves_action::UiSavesAction;
use crate::saves::ui_saves_row::UiSavesRow;

/// Painter of a [`UiSaves`] as a window at the screen's centre, which queues clicks on the model.
///
/// Each save is a striped row with its thumbnail, name, detail, and the Load and Delete buttons; a deletion is
/// confirmed in the row. A name field with Save, and Back, are below the list.
pub struct UiSavesView;

impl UiSavesView {
  /// Title of the window.
  pub const TITLE: &'static str = "Saves";

  /// Height of the list before it scrolls, in points.
  const LIST_HEIGHT: f32 = 360.0;

  /// Size of a thumbnail's cell, in points; the picture is fitted inside, so rows align for any frame shape.
  const THUMBNAIL_SIZE: egui::Vec2 = egui::vec2(128.0, 72.0);

  /// Width of the window's content, in points.
  const WIDTH: f32 = 640.0;

  /// Paints `saves` over `ui` and queues this build's clicks in order.
  pub fn show(ui: &egui::Ui, saves: &mut UiSaves) {
    let mut asked: Vec<UiSavesAction> = Vec::new();
    let mut is_open: bool = true;

    egui::Window::new(Self::TITLE)
      .id(egui::Id::unique("ui_saves"))
      .collapsible(false)
      .resizable(false)
      .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
      .open(&mut is_open)
      .show(ui.ctx(), |ui| {
        ui.set_width(Self::WIDTH);
        Self::show_rows(ui, saves, &mut asked);
        ui.separator();
        Self::show_new(ui, saves, &mut asked);
      });

    if !is_open {
      asked.push(UiSavesAction::Back);
    }

    for action in asked {
      saves.ask(action);
    }
  }

  /// Paints a row for each save, or a line saying there are none or they are being listed, and the notice below.
  fn show_rows(ui: &mut egui::Ui, saves: &mut UiSaves, asked: &mut Vec<UiSavesAction>) {
    // A click changes the row awaiting confirmation only after all rows are painted.
    let mut deleting: Option<Option<String>> = None;

    if saves.get_rows().is_empty() {
      ui.label(if saves.is_listing() {
        "Listing the saves..."
      } else {
        "No saves"
      });
    } else {
      // Keeps the full width, so rows span the window and the scroll bar is at its right edge.
      egui::ScrollArea::vertical()
        .max_height(Self::LIST_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
          for (index, row) in saves.get_rows().iter().enumerate() {
            let fill: egui::Color32 = if index % 2 == 1 {
              ui.visuals().faint_bg_color
            } else {
              egui::Color32::TRANSPARENT
            };

            egui::Frame::new().fill(fill).show(ui, |ui| {
              ui.set_width(ui.available_width());
              Self::show_row(ui, row, saves.get_deleting(), asked, &mut deleting);
            });
          }
        });
    }

    if let Some(notice) = saves.get_notice() {
      ui.weak(notice);
    }

    if let Some(deleting) = deleting {
      saves.set_deleting(deleting);
    }
  }

  /// Paints the thumbnail of `row` centred in a [`Self::THUMBNAIL_SIZE`] cell, blank for a save without one.
  fn show_thumbnail(ui: &mut egui::Ui, row: &UiSavesRow) {
    match &row.thumbnail {
      Some(uri) => {
        ui.add_sized(
          Self::THUMBNAIL_SIZE,
          egui::Image::new(uri.as_str()).fit_to_exact_size(Self::THUMBNAIL_SIZE),
        );
      }
      None => {
        ui.allocate_exact_size(Self::THUMBNAIL_SIZE, egui::Sense::hover());
      }
    }
  }

  /// Paints `row`: the thumbnail, the name over the detail, then Load and Delete, or its confirmation, at the right
  /// edge.
  ///
  /// Load is disabled for a save that cannot be read.
  fn show_row(
    ui: &mut egui::Ui,
    row: &UiSavesRow,
    awaiting: Option<&str>,
    asked: &mut Vec<UiSavesAction>,
    deleting: &mut Option<Option<String>>,
  ) {
    ui.horizontal(|ui| {
      Self::show_thumbnail(ui, row);

      // Laid out from the right, so the buttons keep the edge and the text wraps in the width left.
      ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if awaiting == Some(row.name.as_str()) {
          if ui.button("No").clicked() {
            *deleting = Some(None);
          }

          if ui.button("Yes").clicked() {
            asked.push(UiSavesAction::Delete(row.name.clone()));
            *deleting = Some(None);
          }

          ui.label("Delete?");
        } else if ui.button("Delete").clicked() {
          *deleting = Some(Some(row.name.clone()));
        }

        if ui.add_enabled(row.is_readable, egui::Button::new("Load")).clicked() {
          asked.push(UiSavesAction::Load(row.name.clone()));
        }

        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
          ui.monospace(&row.name);
          ui.weak(&row.detail);
        });
      });
    });
  }

  /// Paints the name field with Save, enabled while a game is played and a name is typed, then Back.
  fn show_new(ui: &mut egui::Ui, saves: &mut UiSaves, asked: &mut Vec<UiSavesAction>) {
    ui.horizontal(|ui| {
      ui.add(
        egui::TextEdit::singleline(saves.get_name_mut())
          .desired_width(240.0)
          .hint_text("New save's name"),
      );

      let name: &str = saves.get_name().trim();

      if ui
        .add_enabled(saves.can_save() && !name.is_empty(), egui::Button::new("Save"))
        .clicked()
      {
        asked.push(UiSavesAction::Save(name.to_owned()));
      }

      if !saves.can_save() {
        ui.weak("No game is played to save");
      }
    });

    if ui.button("Back").clicked() {
      asked.push(UiSavesAction::Back);
    }
  }
}
