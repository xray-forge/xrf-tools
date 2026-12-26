use xrf_collections::OrderedMap;
use xrf_item::{Item, ItemIconSheet, ItemIconSource};
use xrf_ltx::Ltx;
use xrf_math::Rect;
use xrf_vfs::XrayLogicalPath;

use crate::composition::{EquipmentSlotEdits, SlotChoice};

/// Slot of the inventory sheet with the items that share it.
#[derive(Clone, Debug)]
pub struct EquipmentSheetSlot<'a> {
  pub cells: Rect<u32>,
  /// Cells the configs give its first item; they differ from `cells` for a moved slot and are left empty.
  pub read: Rect<u32>,
  /// Items of the slot in config order, at least one.
  pub items: Vec<&'a Item>,
  /// Item a person picked for the slot to show; `None` for a slot of one item.
  pub picked: Option<&'a Item>,
}

impl<'a> EquipmentSheetSlot<'a> {
  /// Returns every slot the `items` of a resolved `ltx` take where `edits` lay them, in the order of their first items.
  ///
  /// An item with a picture elsewhere takes its slot too, since engines that read only the sheet look for it there. A
  /// pick follows its item, is ignored for an item alone in its slot, and the first of two picks in one slot wins.
  pub fn list(ltx: &Ltx, items: &'a [Item], edits: &EquipmentSlotEdits) -> Vec<Self> {
    let mut slots: OrderedMap<Rect<u32>, Self> = OrderedMap::default();

    for item in items {
      let Some(read) = ltx.section(&item.section).and_then(ItemIconSheet::read_cells) else {
        continue;
      };
      let cells: Rect<u32> = edits.place_of(&item.section, read);
      let slot: &mut Self = slots.entry(cells).or_insert_with(|| Self {
        cells,
        read,
        items: Vec::new(),
        picked: None,
      });

      slot.items.push(item);

      if slot.picked.is_none() && edits.is_picked(&item.section) {
        slot.picked = Some(item);
      }
    }

    slots
      .into_values()
      .map(|slot| Self {
        picked: slot.picked.filter(|_| slot.items.len() > 1),
        ..slot
      })
      .collect()
  }

  /// Returns the sections of its items, in config order.
  pub fn list_sections(&self) -> Vec<String> {
    self.items.iter().map(|item| item.section.clone()).collect()
  }

  /// Chooses the item whose picture the slot shows; `find_model` names the model an item may be drawn from.
  ///
  /// An item a person picked wins. Otherwise it is the picture more than half of the pictured items share, since
  /// configs put unlike items in one slot; without such a majority the slot keeps what it showed. Among the items
  /// sharing the picture it takes the first of their most common category, which decides how a model is turned.
  pub fn choose(&self, find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>) -> SlotChoice<'a> {
    let pictured: Vec<(&Item, XrayLogicalPath)> = self
      .items
      .iter()
      .filter_map(|item| Self::find_shown(item, find_model).map(|shown| (*item, shown)))
      .collect();
    let list_unlike = |shown: &XrayLogicalPath| {
      pictured
        .iter()
        .filter(|(_, other)| other != shown)
        .map(|(item, _)| *item)
        .collect()
    };

    if let Some(item) = self.picked {
      return SlotChoice::Item {
        item,
        unlike: Self::find_shown(item, find_model).map_or_else(Vec::new, |shown| list_unlike(&shown)),
        is_picked: true,
      };
    }

    let count_shown = |shown: &XrayLogicalPath| pictured.iter().filter(|(_, other)| other == shown).count();

    let Some((_, shown)) = pictured
      .iter()
      .find(|(_, shown)| count_shown(shown) * 2 > pictured.len())
    else {
      return if pictured.is_empty() {
        SlotChoice::Unpictured
      } else {
        SlotChoice::Disputed
      };
    };
    let alike: Vec<&Item> = pictured
      .iter()
      .filter(|(_, other)| other == shown)
      .map(|(item, _)| *item)
      .collect();
    let count_category = |item: &Item| alike.iter().filter(|other| other.category == item.category).count();
    // `max_by_key` alone would return the last of the most common categories, not the first.
    let most: usize = alike.iter().map(|item| count_category(item)).max().unwrap_or_default();

    alike
      .iter()
      .find(|item| count_category(item) == most)
      .map_or(SlotChoice::Unpictured, |item| SlotChoice::Item {
        item,
        unlike: list_unlike(shown),
        is_picked: false,
      })
  }

  /// Returns what identifies the picture of `item`: the file it names for itself, else its model, rendered already or
  /// not.
  fn find_shown(item: &Item, find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>) -> Option<XrayLogicalPath> {
    match &item.icon.source {
      ItemIconSource::File { texture } => Some(texture.clone()),
      ItemIconSource::Rendered { texture } => Some(item.visual.clone().unwrap_or_else(|| texture.clone())),
      ItemIconSource::Sheet { .. } | ItemIconSource::Model => find_model(item),
    }
  }
}
