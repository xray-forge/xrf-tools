use crate::saves::ui_saves::UiSaves;
use crate::saves::ui_saves_action::UiSavesAction;
use crate::saves::ui_saves_row::UiSavesRow;
use crate::saves::ui_saves_thumbnail::UiSavesThumbnail;

/// Paints a [`UiSaves`] as a window at the screen's centre: the saves in striped rows across the window's width, each
/// with its thumbnail, its name and detail, and Load and Delete at its right edge, a deletion asking its confirm in the row, then a name field with Save and Back. Clicks are queued on the
/// model. The thumbnails' textures are kept in the context's memory between builds, uploaded once each and dropped once
/// their rows are no longer listed.
pub struct UiSavesView;

impl UiSavesView {
  /// Title of the window.
  pub const TITLE: &'static str = "Saves";

  /// Height of the list before it scrolls, in points.
  const LIST_HEIGHT: f32 = 360.0;

  /// Size of a thumbnail's cell, in points, its picture fitted and centred inside, so rows align whatever the shape of
  /// the frame each was taken from.
  const THUMBNAIL_SIZE: egui::Vec2 = egui::vec2(128.0, 72.0);

  /// Width of the window's content, in points.
  const WIDTH: f32 = 640.0;

  /// Paints `saves` over `ui`, queuing this build's clicks in the order made.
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

  /// Paints the saves, a row each, or what stands in for them, and the notice under them.
  fn show_rows(ui: &mut egui::Ui, saves: &mut UiSaves, asked: &mut Vec<UiSavesAction>) {
    // A click on Delete, Yes or No changes which row awaits its confirm, after the rows are painted.
    let mut deleting: Option<Option<String>> = None;

    if saves.get_rows().is_empty() {
      ui.label(if saves.is_listing() {
        "Listing the saves..."
      } else {
        "No saves"
      });
    } else {
      let textures: Vec<(String, egui::TextureHandle)> = Self::keep_textures(ui.ctx(), saves.get_rows());

      // Not shrunk to its rows, so they span the window and the scroll bar stands at its right edge.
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
              Self::show_row(ui, row, &textures, saves.get_deleting(), asked, &mut deleting);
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

  /// Returns the textures of the thumbnails `rows` show, uploading those not yet kept, and keeps only them in the
  /// context's memory, freeing those of saves no longer listed or written again since.
  fn keep_textures(ctx: &egui::Context, rows: &[UiSavesRow]) -> Vec<(String, egui::TextureHandle)> {
    let id: egui::Id = egui::Id::unique("ui_saves_textures");
    let mut kept: Vec<(String, egui::TextureHandle)> = ctx.data_mut(|data| {
      data
        .remove_temp::<Vec<(String, egui::TextureHandle)>>(id)
        .unwrap_or_default()
    });
    let textures: Vec<(String, egui::TextureHandle)> = rows
      .iter()
      .filter_map(|row| row.thumbnail.as_ref().filter(|thumbnail| thumbnail.is_whole()))
      .map(|thumbnail: &UiSavesThumbnail| {
        let found: Option<usize> = kept.iter().position(|(key, _)| *key == thumbnail.key);
        let texture: egui::TextureHandle = match found {
          Some(index) => kept.swap_remove(index).1,
          None => ctx.load_texture(
            format!("ui_saves_{}", thumbnail.key),
            egui::ColorImage::from_rgba_unmultiplied([thumbnail.width, thumbnail.height], &thumbnail.rgba),
            egui::TextureOptions::LINEAR,
          ),
        };

        (thumbnail.key.clone(), texture)
      })
      .collect();

    ctx.data_mut(|data| data.insert_temp(id, textures.clone()));

    textures
  }

  /// Paints `row`'s thumbnail fitted and centred in a [`Self::THUMBNAIL_SIZE`] cell, left blank for a save with none.
  fn show_thumbnail(ui: &mut egui::Ui, row: &UiSavesRow, textures: &[(String, egui::TextureHandle)]) {
    let texture: Option<&egui::TextureHandle> = row
      .thumbnail
      .as_ref()
      .and_then(|thumbnail| textures.iter().find(|(key, _)| *key == thumbnail.key))
      .map(|(_, texture)| texture);
    let (cell, _): (egui::Rect, egui::Response) = ui.allocate_exact_size(Self::THUMBNAIL_SIZE, egui::Sense::hover());

    if let Some(texture) = texture {
      let size: egui::Vec2 = texture.resolution_vec2();
      let scale: f32 = (cell.width() / size.x).min(cell.height() / size.y);

      egui::Image::new(texture).paint_at(ui, egui::Rect::from_center_size(cell.center(), size * scale));
    }
  }

  /// Paints `row`: its thumbnail, its name over its detail, then at the right edge Load while it reads, and Delete, or
  /// its confirm while it awaits one.
  fn show_row(
    ui: &mut egui::Ui,
    row: &UiSavesRow,
    textures: &[(String, egui::TextureHandle)],
    awaiting: Option<&str>,
    asked: &mut Vec<UiSavesAction>,
    deleting: &mut Option<Option<String>>,
  ) {
    ui.horizontal(|ui| {
      Self::show_thumbnail(ui, row, textures);

      // Right to left, so the buttons keep the right edge and the text takes the width left, wrapping in it.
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

  /// Paints the name field with Save, offered while a game is played and a name is typed, then Back.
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
