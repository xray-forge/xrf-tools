use std::sync::Arc;

use crate::menu_bar::developer_menu_bar::DeveloperMenuBar;
use crate::menu_bar::developer_menu_item::DeveloperMenuItem;

/// Draws a `DeveloperMenuBar` as an egui menu bar: one button per menu, whose popup lists items with label, console
/// line hint, check mark and group separators. Clicking an item queues its line and closes the menu, as clicking
/// outside does.
pub(crate) struct DeveloperMenuBarView;

impl DeveloperMenuBarView {
  /// Draws `menu_bar` into `ui` as one row, nothing without menus, queuing clicked lines.
  pub(crate) fn show(ui: &mut egui::Ui, menu_bar: &mut DeveloperMenuBar) {
    if menu_bar.get_menus().is_empty() {
      return;
    }

    let mut asked: Vec<String> = Vec::new();

    egui::MenuBar::new().ui(ui, |ui| {
      for menu in menu_bar.get_menus() {
        ui.menu_button(egui::RichText::new(&menu.title).monospace(), |ui| {
          for (index, item) in menu.items.iter().enumerate() {
            // A group at the menu's top needs no line over it.
            if item.is_group_start && index > 0 {
              ui.separator();
            }

            if Self::show_item(ui, item) {
              asked.push(item.line.clone());
            }
          }
        });
      }
    });

    for line in asked {
      menu_bar.ask(line);
    }
  }

  /// Draws `item` with its label left and line right, returning whether it was clicked.
  fn show_item(ui: &mut egui::Ui, item: &DeveloperMenuItem) -> bool {
    // The check and the label lead, flush left: `left_text` would grow room between them.
    let button = egui::Button::new((
      Self::create_check(item),
      egui::RichText::new(&item.label).monospace(),
      egui::Atom::grow(),
    ))
    .shortcut_text(egui::RichText::new(&item.line).monospace().weak())
    .selected(item.is_checked);

    ui.add(button).clicked()
  }

  /// Returns a check painted like egui's checkbox in the text colour when `item` is checked, or matching space so
  /// labels align. Painted because the monospace font has no check glyph.
  fn create_check(item: &DeveloperMenuItem) -> egui::Atom<'static> {
    let is_checked: bool = item.is_checked;

    egui::AtomKind::closure(move |ui, _| {
      let size: egui::Vec2 = egui::Vec2::splat(ui.spacing().icon_width);

      egui::IntoSizedResult {
        intrinsic_size: size,
        sized: egui::SizedAtomKind::Paint {
          paint: Arc::new(move |ui: &egui::Ui, args: egui::AtomPaintArgs| {
            if !is_checked {
              return;
            }

            let rect: egui::Rect = args.rect.shrink(args.rect.width() * 0.2);

            ui.painter().add(egui::Shape::line(
              vec![
                egui::pos2(rect.left(), rect.center().y),
                egui::pos2(rect.center().x - rect.width() * 0.1, rect.bottom()),
                egui::pos2(rect.right(), rect.top()),
              ],
              egui::Stroke::new(2.0, args.fallback_text_color),
            ));
          }),
          size,
        },
      }
    })
    .into()
  }
}
