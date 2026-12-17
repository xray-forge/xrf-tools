use xrf_collections::OrderedMap;
use xrf_item::{Item, ItemIconSheet, ItemIconSource};
use xrf_ltx::Ltx;
use xrf_math::Rect;
use xrf_vfs::XrayLogicalPath;

use crate::composition::SlotChoice;

/// A slot of the inventory sheet and the items showing what lies in it.
#[derive(Clone, Debug)]
pub struct EquipmentSheetSlot<'a> {
  pub cells: Rect<u32>,
  /// Every item declared in it, in the order the configs declare them; one at least.
  pub items: Vec<&'a Item>,
}

impl<'a> EquipmentSheetSlot<'a> {
  /// Every slot the `items` of a resolved `ltx` take, in the order it declares their first items. An item with a
  /// picture elsewhere takes its slot too, as engines reading only the sheet look for it there.
  pub fn list(ltx: &Ltx, items: &'a [Item]) -> Vec<Self> {
    let mut slots: OrderedMap<Rect<u32>, Self> = OrderedMap::default();

    for item in items {
      let Some(cells) = ltx.section(&item.section).and_then(ItemIconSheet::read_cells) else {
        continue;
      };

      slots
        .entry(cells)
        .or_insert_with(|| Self {
          cells,
          items: Vec::new(),
        })
        .items
        .push(item);
    }

    slots.into_values().collect()
  }

  /// Chooses the item whose picture the slot shows, `find_model` naming the model an item may be drawn from.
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
    let (alike, unlike): (Vec<_>, Vec<_>) = pictured.iter().partition(|(_, other)| other == shown);
    let count_category = |item: &Item| {
      alike
        .iter()
        .filter(|(other, _)| other.category == item.category)
        .count()
    };
    // The first of the commonest, where `max_by_key` alone would answer the last.
    let most: usize = alike
      .iter()
      .map(|(item, _)| count_category(item))
      .max()
      .unwrap_or_default();

    alike
      .iter()
      .find(|(item, _)| count_category(item) == most)
      .map_or(SlotChoice::Unpictured, |(item, _)| SlotChoice::Item {
        item,
        unlike: unlike.into_iter().map(|(item, _)| *item).collect(),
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
