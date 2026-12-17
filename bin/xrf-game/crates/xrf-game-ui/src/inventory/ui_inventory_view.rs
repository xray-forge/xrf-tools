use crate::inventory::ui_inventory::UiInventory;
use crate::inventory::ui_inventory_action::UiInventoryAction;
use crate::inventory::ui_inventory_item::UiInventoryItem;
use crate::inventory::ui_inventory_quick::UiInventoryQuick;
use crate::item::ui_item_picture_view::UiItemPictureView;

/// Paints a [`UiInventory`] as a window at the screen's centre into a lent `egui::Ui`, answering what was clicked.
pub struct UiInventoryView;

impl UiInventoryView {
  /// Window title, which also names it to assistive technology.
  pub const TITLE: &'static str = "Inventory";

  /// Height of the item list before it scrolls, in points.
  const LIST_HEIGHT: f32 = 420.0;

  /// Points an item picture's grid cell is drawn at, before a picture too big for its box is scaled down.
  const CELL: f32 = 24.0;

  /// The box a row's picture is fitted into, in points, and so the row's height.
  const PICTURE_WIDTH: f32 = 120.0;
  const ROW: f32 = 48.0;

  /// Width of the name column, in points: a longer name is cut, never wrapped mid-word.
  const NAME_WIDTH: f32 = 180.0;

  /// Paints `inventory` over `ui` and returns the clicks of this build, in the order made.
  pub fn show(ui: &egui::Ui, inventory: &UiInventory) -> Vec<UiInventoryAction> {
    let mut actions: Vec<UiInventoryAction> = Vec::new();
    let mut is_open: bool = true;

    egui::Window::new(Self::TITLE)
      .id(egui::Id::unique("ui_inventory"))
      .collapsible(false)
      .resizable(false)
      .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
      .open(&mut is_open)
      .show(ui.ctx(), |ui| {
        ui.label(&inventory.weight);
        Self::show_quick(ui, &inventory.quick, &mut actions);
        ui.separator();
        Self::show_items(ui, inventory, &mut actions);
      });

    if !is_open {
      actions.push(UiInventoryAction::Close);
    }

    actions
  }

  /// Paints the quick slots in a row, each its text or `empty`, a slot naming a section with a button emptying it.
  fn show_quick(ui: &mut egui::Ui, quick: &[UiInventoryQuick], actions: &mut Vec<UiInventoryAction>) {
    ui.horizontal(|ui| {
      for slot in quick {
        egui::Frame::group(ui.style()).show(ui, |ui| {
          ui.label(format!("{}: {}", slot.slot, slot.text.as_deref().unwrap_or("empty")));

          if slot.text.is_some()
            && ui
              .small_button("x")
              .on_hover_text(format!("Empty quick slot {}", slot.slot))
              .clicked()
          {
            actions.push(UiInventoryAction::ClearQuick { slot: slot.slot });
          }
        });
      }
    });
  }

  /// Paints the items in a striped grid, one a row: picture, name over section where they differ (its details on
  /// hover), place, weight, uses left, and the buttons each allows.
  fn show_items(ui: &mut egui::Ui, inventory: &UiInventory, actions: &mut Vec<UiInventoryAction>) {
    if inventory.items.is_empty() {
      ui.label("Nothing carried");

      return;
    }

    egui::ScrollArea::vertical()
      .max_height(Self::LIST_HEIGHT)
      .show(ui, |ui| {
        egui::Grid::new("ui_inventory_items").striped(true).show(ui, |ui| {
          for item in &inventory.items {
            let picture: egui::Vec2 = egui::vec2(Self::PICTURE_WIDTH, Self::ROW);

            match &item.picture {
              Some(shown) => {
                UiItemPictureView::show(ui, shown, Self::CELL, picture);
              }
              None => {
                ui.allocate_exact_size(picture, egui::Sense::hover());
              }
            }

            ui.vertical(|ui| {
              ui.set_width(Self::NAME_WIDTH);
              ui.add(egui::Label::new(&item.name).truncate());

              if item.section != item.name {
                ui.add(egui::Label::new(egui::RichText::new(&item.section).small().weak()).truncate());
              }
            })
            .response
            .on_hover_ui(|ui| {
              for line in &item.details {
                ui.label(line);
              }
            });
            ui.label(&item.place);
            ui.label(&item.weight);
            ui.label(item.uses.as_deref().unwrap_or_default());
            actions.extend(ui.horizontal(|ui| Self::show_buttons(ui, item, &inventory.quick)).inner);
            ui.end_row();
          }
        });
      });
  }

  /// Paints `item`'s buttons, returning the one clicked: use while it has a use left, drop where it may be, and for an
  /// eatable each of `quick`'s slot numbers, putting it there. A pointer release clicks one button at most.
  fn show_buttons(ui: &mut egui::Ui, item: &UiInventoryItem, quick: &[UiInventoryQuick]) -> Option<UiInventoryAction> {
    let mut clicked: Option<UiInventoryAction> = None;

    if item.is_usable && ui.button("Use").clicked() {
      clicked = Some(UiInventoryAction::Use { item: item.id });
    }

    if item.is_droppable && ui.button("Drop").clicked() {
      clicked = Some(UiInventoryAction::Drop { item: item.id });
    }

    if item.is_eatable {
      for slot in quick.iter().map(|quick| quick.slot) {
        if ui
          .small_button(slot.to_string())
          .on_hover_text(format!("Put in quick slot {slot}"))
          .clicked()
        {
          clicked = Some(UiInventoryAction::SetQuick {
            slot,
            section: item.section.clone(),
          });
        }
      }
    }

    clicked
  }
}
