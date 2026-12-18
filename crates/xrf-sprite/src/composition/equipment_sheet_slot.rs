use xrf_collections::OrderedMap;
use xrf_item::{Item, ItemIconSheet, ItemIconSource};
use xrf_ltx::Ltx;
use xrf_math::Rect;
use xrf_vfs::XrayLogicalPath;

use crate::composition::{EquipmentSlotEdits, SlotChoice};

/// A slot of the inventory sheet and the items showing what lies in it.
#[derive(Clone, Debug)]
pub struct EquipmentSheetSlot<'a> {
  pub cells: Rect<u32>,
  /// Where its configs lay its first item: `cells` but for a slot laid elsewhere, whose old cells are left empty.
  pub read: Rect<u32>,
  /// Every item declared in it, in the order the configs declare them; one at least.
  pub items: Vec<&'a Item>,
  /// The item a person picked for it to show among those sharing it; none where it has one item.
  pub picked: Option<&'a Item>,
}

impl<'a> EquipmentSheetSlot<'a> {
  /// Every slot the `items` of a resolved `ltx` take where `edits` lay them, in the order it declares their first
  /// items. An item with a picture elsewhere takes its slot too, as engines reading only the sheet look for it there. A
  /// pick names the item, so it goes where the item does; one left alone in a slot has nothing to be picked among, and
  /// of two picked into one slot the first declared is shown, as the editor shows it.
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

  /// The sections of its items, in the order the configs declare them.
  pub fn list_sections(&self) -> Vec<String> {
    self.items.iter().map(|item| item.section.clone()).collect()
  }

  /// Chooses the item whose picture the slot shows, `find_model` naming the model an item may be drawn from: the one a
  /// person picked, else one of the most alike.
  ///
  /// Configs put unlike items in one slot: a quest's copy in a gun's, or everything never carried in the first. So the
  /// picture is the one most of its items have, and where no more than half share any, what the slot showed is the
  /// better guess. Of those sharing it, one of their commonest category is shown, as that decides how a model is
  /// turned.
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
    // The first of the commonest, where `max_by_key` alone would answer the last.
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

  /// What the picture of `item` is of: the file it names for itself, else its model, whether it was rendered before or
  /// is yet to be.
  fn find_shown(item: &Item, find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>) -> Option<XrayLogicalPath> {
    match &item.icon.source {
      ItemIconSource::File { texture } => Some(texture.clone()),
      ItemIconSource::Rendered { texture } => Some(item.visual.clone().unwrap_or_else(|| texture.clone())),
      ItemIconSource::Sheet { .. } | ItemIconSource::Model => find_model(item),
    }
  }
}
