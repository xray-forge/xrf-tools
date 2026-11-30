use std::sync::Arc;

use crate::bar::developer_bar::DeveloperBar;
use crate::bar::developer_menu_item::DeveloperMenuItem;

/// Draws a `DeveloperBar` as egui's menu bar: a button a menu, whose popup lists its items, each its label, its console
/// line as its hint, and a check painted before it where it is marked, a line drawn over each item that begins a group
/// below the first. A click on an item keeps its line in the bar and
/// closes the menu, as a click outside the menu does.
pub(crate) struct DeveloperBarView;

impl DeveloperBarView {
  /// Draws `bar` into `ui` as one row, nothing where it has no menu, keeping the lines its items asked.
  pub(crate) fn show(ui: &mut egui::Ui, bar: &mut DeveloperBar) {
    if bar.get_menus().is_empty() {
      return;
    }

    let mut asked: Vec<String> = Vec::new();

    egui::MenuBar::new().ui(ui, |ui| {
      for menu in bar.get_menus() {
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
      bar.ask(line);
    }
  }

  /// Draws `item`, its label on the left and its line on the right, answering whether it was clicked.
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

  /// A check as egui's checkbox paints one, in the text's colour, where `item` is marked; room for one where not, so
  /// labels line up. Painted rather than written, as the monospace font has no check glyph.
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
