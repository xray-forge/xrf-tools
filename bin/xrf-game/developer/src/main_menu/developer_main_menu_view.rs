use crate::main_menu::developer_main_menu::DeveloperMainMenu;
use crate::main_menu::developer_main_menu_item::DeveloperMainMenuItem;

/// Draws a `DeveloperMainMenu` as a centred column of buttons on a dark backing, each hinting its console line, over
/// the whole window dimmed when it shows over a game. Clicking a button queues its line.
pub(crate) struct DeveloperMainMenuView;

impl DeveloperMainMenuView {
  /// Width of every button, in points, so the column reads as one block.
  const BUTTON_WIDTH: f32 = 280.0;

  /// Opacity of the black laid over a paused game.
  const DIM: u8 = 160;

  /// Paints the dimming over all of `ui` when `menu` shows over a game; under everything the layer draws after it.
  pub(crate) fn dim(ui: &egui::Ui, menu: &DeveloperMainMenu) {
    if menu.is_over_game() {
      ui.painter()
        .rect_filled(ui.ctx().content_rect(), 0.0, egui::Color32::from_black_alpha(Self::DIM));
    }
  }

  /// Draws `menu`'s buttons centred in `ui`, nothing without buttons, queuing clicked lines.
  pub(crate) fn show(ui: &egui::Ui, menu: &mut DeveloperMainMenu) {
    if menu.get_items().is_empty() {
      return;
    }

    let mut asked: Vec<String> = Vec::new();

    egui::Area::new(egui::Id::unique("developer_main_menu"))
      .order(egui::Order::Foreground)
      .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(220))
          .inner_margin(16.0)
          .corner_radius(4.0)
          .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;

            for item in menu.get_items() {
              if Self::show_item(ui, item) {
                asked.push(item.line.clone());
              }
            }
          });
      });

    for line in asked {
      menu.ask(line);
    }
  }

  /// Draws `item` with its label left and its line right, returning whether it was clicked.
  fn show_item(ui: &mut egui::Ui, item: &DeveloperMainMenuItem) -> bool {
    let button = egui::Button::new(egui::RichText::new(&item.label).monospace().size(18.0))
      .shortcut_text(egui::RichText::new(&item.line).monospace().weak())
      .min_size(egui::vec2(Self::BUTTON_WIDTH, 36.0));

    ui.add(button).clicked()
  }
}
