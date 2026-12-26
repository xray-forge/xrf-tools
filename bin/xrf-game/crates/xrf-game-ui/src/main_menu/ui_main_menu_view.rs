use crate::main_menu::ui_main_menu::UiMainMenu;
use crate::main_menu::ui_main_menu_ask::UiMainMenuAsk;
use crate::main_menu::ui_main_menu_item::UiMainMenuItem;

/// Painter of a `UiMainMenu` as a centred column of buttons on a dark backing.
///
/// A button shows its console line as a hint, and a click queues its request. The window is dimmed when the menu shows
/// over a game.
pub struct UiMainMenuView;

impl UiMainMenuView {
  /// Width of every button, in points, so the column reads as one block.
  const BUTTON_WIDTH: f32 = 280.0;

  /// Opacity of the black laid over a paused game.
  const DIM: u8 = 160;

  /// Dims all of `ui` when `menu` shows over a game; call it before painting anything else.
  pub fn dim(ui: &egui::Ui, menu: &UiMainMenu) {
    if menu.is_over_game() {
      ui.painter()
        .rect_filled(ui.ctx().content_rect(), 0.0, egui::Color32::from_black_alpha(Self::DIM));
    }
  }

  /// Draws the buttons of `menu` centred in `ui` and queues the requests of clicked ones; draws nothing without
  /// buttons.
  pub fn show(ui: &egui::Ui, menu: &mut UiMainMenu) {
    if menu.get_items().is_empty() {
      return;
    }

    let mut asked: Vec<UiMainMenuAsk> = Vec::new();

    egui::Area::new(egui::Id::unique("ui_main_menu"))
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
                asked.push(item.ask.clone());
              }
            }
          });
      });

    for ask in asked {
      menu.ask(ask);
    }
  }

  /// Draws `item` with its label left and its console line, if any, right, and returns whether it was clicked.
  fn show_item(ui: &mut egui::Ui, item: &UiMainMenuItem) -> bool {
    let mut button: egui::Button<'_> = egui::Button::new(egui::RichText::new(&item.label).monospace().size(18.0))
      .min_size(egui::vec2(Self::BUTTON_WIDTH, 36.0));

    if let UiMainMenuAsk::Line(line) = &item.ask {
      button = button.shortcut_text(egui::RichText::new(line).monospace().weak());
    }

    ui.add(button).clicked()
  }
}
