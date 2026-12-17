use crate::search::ui_search::UiSearch;
use crate::search::ui_search_action::UiSearchAction;
use crate::search::ui_search_item::UiSearchItem;
use crate::search::ui_search_side::UiSearchSide;

/// Paints a [`UiSearch`] as a two-pane window at the screen's centre into a lent `egui::Ui`, the player's side on the
/// left and the searched holder's on the right, answering what was clicked.
pub struct UiSearchView;

impl UiSearchView {
  /// Heading of the player's side.
  pub const CARRIED: &'static str = "Carried";

  /// Height of each side's list before it scrolls, in points.
  const LIST_HEIGHT: f32 = 420.0;

  /// Paints `search` over `ui` and returns the clicks of this build, in the order made.
  pub fn show(ui: &egui::Ui, search: &UiSearch) -> Vec<UiSearchAction> {
    let mut actions: Vec<UiSearchAction> = Vec::new();
    let mut is_open: bool = true;

    egui::Window::new(&search.title)
      .id(egui::Id::unique("ui_search"))
      .collapsible(false)
      .resizable(false)
      .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
      .open(&mut is_open)
      .show(ui.ctx(), |ui| {
        ui.columns(2, |columns| {
          columns[0].heading(Self::CARRIED);
          columns[0].label(&search.weight);
          Self::show_items(&mut columns[0], UiSearchSide::Carried, &search.carried, &mut actions);

          columns[1].heading(&search.title);

          if !search.searched.is_empty() && columns[1].button("Take all").clicked() {
            actions.push(UiSearchAction::TakeAll);
          }

          Self::show_items(&mut columns[1], UiSearchSide::Searched, &search.searched, &mut actions);
        });
      });

    if !is_open {
      actions.push(UiSearchAction::Close);
    }

    actions
  }

  /// Paints `side`'s items in a striped grid, one a row: name, weight, uses left and the side's one button where
  /// it may move.
  fn show_items(ui: &mut egui::Ui, side: UiSearchSide, items: &[UiSearchItem], actions: &mut Vec<UiSearchAction>) {
    if items.is_empty() {
      ui.label("Nothing");

      return;
    }

    egui::ScrollArea::vertical()
      .id_salt(side.get_id())
      .max_height(Self::LIST_HEIGHT)
      .show(ui, |ui| {
        egui::Grid::new(side.get_id()).striped(true).show(ui, |ui| {
          for item in items {
            ui.label(&item.name);
            ui.label(&item.weight);
            ui.label(item.uses.as_deref().unwrap_or_default());

            if item.is_movable && ui.button(side.get_button()).clicked() {
              actions.push(side.ask(item.id));
            }

            ui.end_row();
          }
        });
      });
  }
}
