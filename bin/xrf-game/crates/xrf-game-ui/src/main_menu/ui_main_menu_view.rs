use egui::AtomExt;

use crate::main_menu::ui_main_menu::UiMainMenu;
use crate::main_menu::ui_main_menu_ask::UiMainMenuAsk;
use crate::main_menu::ui_main_menu_difficulty::UiMainMenuDifficulty;
use crate::main_menu::ui_main_menu_item::UiMainMenuItem;

/// Painter of a `UiMainMenu` as a column of buttons on a dark backing, with the difficulties under them.
///
/// The column hangs from a fixed height and keeps its width, so no pick moves a button under the pointer. A button
/// shows its console line as a hint, whole while hovered, and a click queues its request. A difficulty shows its
/// presets, of which a click picks one, and its values. The window is dimmed when the menu shows over a game.
pub struct UiMainMenuView;

impl UiMainMenuView {
  /// Width of the column, in points.
  const WIDTH: f32 = 360.0;

  /// Part of the view's height above the column.
  const TOP: f32 = 0.2;

  /// Space between the column and the edge of its backing, in points.
  const MARGIN: f32 = 16.0;

  /// Least and most height of the difficulties, in points, past which they scroll. Between them they end at the view's
  /// edge, since a column past it would be moved up.
  const DIFFICULTIES_HEIGHT: (f32, f32) = (40.0, 240.0);

  /// Opacity of the black laid over a paused game.
  const DIM: u8 = 160;

  /// Dims all of `ui` when `menu` shows over a game; call it before painting anything else.
  pub fn dim(ui: &egui::Ui, menu: &UiMainMenu) {
    if menu.is_over_game() {
      ui.painter()
        .rect_filled(ui.ctx().content_rect(), 0.0, egui::Color32::from_black_alpha(Self::DIM));
    }
  }

  /// Draws the buttons and the difficulties of `menu` in `ui` and queues the requests of clicked ones; draws
  /// nothing without buttons.
  pub fn show(ui: &egui::Ui, menu: &mut UiMainMenu) {
    if menu.get_items().is_empty() {
      return;
    }

    let mut asked: Vec<UiMainMenuAsk> = Vec::new();

    egui::Area::new(egui::Id::unique("ui_main_menu"))
      .order(egui::Order::Foreground)
      .anchor(
        egui::Align2::CENTER_TOP,
        egui::vec2(0.0, ui.ctx().content_rect().height() * Self::TOP),
      )
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(220))
          .inner_margin(Self::MARGIN)
          .corner_radius(4.0)
          .show(ui, |ui| {
            ui.set_width(Self::WIDTH);
            ui.spacing_mut().item_spacing.y = 8.0;

            for item in menu.get_items() {
              if Self::show_item(ui, item) {
                asked.push(item.ask.clone());
              }
            }

            if !menu.get_difficulties().is_empty() {
              Self::show_difficulties(ui, menu.get_difficulties(), &mut asked);
            }
          });
      });

    for ask in asked {
      menu.ask(ask);
    }
  }

  /// Draws a row for each of `difficulties` and adds the presets clicked to `asked`.
  fn show_difficulties(ui: &mut egui::Ui, difficulties: &[UiMainMenuDifficulty], asked: &mut Vec<UiMainMenuAsk>) {
    ui.separator();

    let (least, most): (f32, f32) = Self::DIFFICULTIES_HEIGHT;
    // From where the column hangs, not from where it is, which a column too high would have moved.
    let above: f32 = ui.cursor().top() - ui.min_rect().top() + 2.0 * Self::MARGIN;
    let left: f32 = ui.ctx().content_rect().height() * (1.0 - Self::TOP) - above;
    let height: f32 = left.clamp(least, most);

    egui::ScrollArea::vertical()
      .max_height(height)
      // An area offers no height past its last size, which would keep the list at its first.
      .min_scrolled_height(height)
      .auto_shrink([false, true])
      .show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;

        for difficulty in difficulties {
          ui.label(egui::RichText::new(&difficulty.name).monospace().strong());
          ui.horizontal_wrapped(|ui| {
            for preset in &difficulty.presets {
              let label: egui::RichText = egui::RichText::new(preset).monospace();

              if ui.selectable_label(*preset == difficulty.preset, label).clicked() {
                asked.push(UiMainMenuAsk::Preset {
                  difficulty: difficulty.name.clone(),
                  preset: preset.clone(),
                });
              }
            }
          });

          for value in &difficulty.values {
            ui.label(egui::RichText::new(value).monospace().weak());
          }
        }
      });
  }

  /// Draws `item` with its label left and its console line, if any, right, and returns whether it was clicked.
  fn show_item(ui: &mut egui::Ui, item: &UiMainMenuItem) -> bool {
    let button: egui::Button<'_> = egui::Button::new(egui::RichText::new(&item.label).monospace().size(18.0))
      .min_size(egui::vec2(Self::WIDTH, 36.0))
      .truncate();

    match &item.ask {
      UiMainMenuAsk::Line(line) => ui
        // The line gives way to the label.
        .add(button.shortcut_text(egui::RichText::new(line).monospace().weak().atom_shrink(true)))
        .on_hover_text(line)
        .clicked(),
      _ => ui.add(button).clicked(),
    }
  }
}
