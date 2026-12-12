use crate::loot::ui_loot::UiLoot;
use crate::loot::ui_loot_action::UiLootAction;
use crate::loot::ui_loot_item::UiLootItem;
use crate::loot::ui_loot_side::UiLootSide;

/// Paints a [`UiLoot`] as a two-pane window at the screen's centre into a lent `egui::Ui`, the player's side on the
/// left and the searched holder's on the right, answering what was clicked.
pub struct UiLootView;

impl UiLootView {
  /// Heading of the player's side.
  pub const CARRIED: &'static str = "Carried";

  /// Height of each side's list before it scrolls, in points.
  const LIST_HEIGHT: f32 = 420.0;

  /// Paints `loot` over `ui` and returns the clicks of this build, in the order made.
  pub fn show(ui: &egui::Ui, loot: &UiLoot) -> Vec<UiLootAction> {
    let mut actions: Vec<UiLootAction> = Vec::new();
    let mut is_open: bool = true;

    egui::Window::new(&loot.title)
      .id(egui::Id::unique("ui_loot"))
      .collapsible(false)
      .resizable(false)
      .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
      .open(&mut is_open)
      .show(ui.ctx(), |ui| {
        ui.columns(2, |columns| {
          columns[0].heading(Self::CARRIED);
          columns[0].label(&loot.weight);
          Self::show_items(&mut columns[0], UiLootSide::Carried, &loot.carried, &mut actions);

          columns[1].heading(&loot.title);

          if !loot.searched.is_empty() && columns[1].button("Take all").clicked() {
            actions.push(UiLootAction::TakeAll);
          }

          Self::show_items(&mut columns[1], UiLootSide::Searched, &loot.searched, &mut actions);
        });
      });

    if !is_open {
      actions.push(UiLootAction::Close);
    }

    actions
  }

  /// Paints `side`'s items in a striped grid, one a row: name, weight, uses left and the side's one button.
  fn show_items(ui: &mut egui::Ui, side: UiLootSide, items: &[UiLootItem], actions: &mut Vec<UiLootAction>) {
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

            if ui.button(side.get_button()).clicked() {
              actions.push(side.ask(item.id));
            }

            ui.end_row();
          }
        });
      });
  }
}
