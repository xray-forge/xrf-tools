use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionLoader, DefinitionTable};
use xrf_game_serialization::StateKeySpace;

use crate::item::item_definition::ItemDefinition;
use crate::place::item_place::ItemPlace;
use crate::slot::equip_type_definition::EquipTypeDefinition;
use crate::slot::slot_definition::SlotDefinition;
use crate::slot::slot_id::SlotId;

/// Slots of a tree's definitions, in their order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotDefinitions {
  slots: DefinitionTable<SlotId, SlotDefinition>,
}

impl SlotDefinitions {
  /// Words that commands take in place of a slot, so no slot has them for a name: the pack, and empty hands.
  const RESERVED_NAMES: [&'static str; 2] = [ItemPlace::PACK, "none"];

  /// Creates the table of `slots`, by name.
  pub fn new(slots: BTreeMap<String, SlotDefinition>) -> Self {
    Self {
      slots: DefinitionTable::in_order(slots, |slot| slot.order),
    }
  }

  /// Reads every slot and equip type of `loader`.
  ///
  /// It is a failure for a slot to take nothing, to fill from an equip type that it does not take, to be refilled when
  /// it fills from none, and to be named as commands name the pack or empty hands.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    // An equip type is its name alone, which the references to it are checked against.
    loader.read::<EquipTypeDefinition>();

    let slots: BTreeMap<String, SlotDefinition> = loader.read::<SlotDefinition>();

    for (name, slot) in &slots {
      if Self::RESERVED_NAMES.contains(&name.as_str()) {
        loader.push_definition_failure::<SlotDefinition>(name, "has a name that commands take for no slot");
      }

      if slot.takes.is_empty() {
        loader.push_failure::<SlotDefinition>(name, "takes", "is missing, so no item fits the slot");
      }

      for filling in &slot.fills_from {
        if !slot.takes.contains(filling) {
          loader.push_failure::<SlotDefinition>(
            name,
            "fills_from",
            format!("names '{}', which the slot does not take", filling.get_name()),
          );
        }
      }

      if slot.is_refilled && slot.fills_from.is_empty() {
        loader.push_failure::<SlotDefinition>(
          name,
          "is_refilled",
          "needs an equip type in 'fills_from' to refill from",
        );
      }
    }

    let mut read: Self = Self::new(slots);

    read.slots.read_fingerprints::<SlotDefinition>(loader);
    read
  }

  /// Returns each slot with its id, in their order.
  pub fn iter(&self) -> impl Iterator<Item = (SlotId, &SlotDefinition)> {
    self.slots.iter()
  }

  /// Returns the slot `id`, or `None` for an id of another game's slots.
  pub fn get(&self, id: SlotId) -> Option<&SlotDefinition> {
    self.slots.get(id)
  }

  /// Returns the name of the slot `id`, or `None` for an id of another game's slots.
  pub fn get_name(&self, id: SlotId) -> Option<&str> {
    self.slots.get_name(id)
  }

  /// Returns the id of the slot `name`, or `None` for a name that nothing declares.
  pub fn find(&self, name: &str) -> Option<SlotId> {
    self.slots.find(name)
  }

  /// Returns the index of each of `items` that no slot of the item `holder` has a place for, when they are put into it
  /// in their order while it is empty.
  pub fn list_unfitted<'a>(
    &self,
    holder: &ItemDefinition,
    items: impl IntoIterator<Item = &'a ItemDefinition>,
  ) -> Vec<usize> {
    let mut left: Vec<(&SlotDefinition, u32)> = self
      .slots
      .iter()
      .filter_map(|(id, slot)| Some((slot, *holder.slots.get(self.get_name(id)?)?)))
      .collect();

    items
      .into_iter()
      .enumerate()
      .filter_map(|(index, item)| {
        let place: Option<&mut (&SlotDefinition, u32)> =
          left.iter_mut().find(|(slot, count)| *count > 0 && slot.is_taking(item));

        match place {
          Some((_, count)) => {
            *count -= 1;

            None
          }
          None => Some(index),
        }
      })
      .collect()
  }

  /// Returns each slot that `item` can be worn in, in their order.
  pub(crate) fn iter_worn(&self, item: &ItemDefinition) -> impl Iterator<Item = (SlotId, &SlotDefinition)> {
    self
      .iter()
      .filter(|(_, slot)| slot.worn_share.is_some() && slot.is_taking(item))
  }

  /// Returns whether `item` can be worn: only then does it protect and change its wearer.
  pub fn is_wearable(&self, item: &ItemDefinition) -> bool {
    self.iter_worn(item).next().is_some()
  }

  /// Returns the key space by which a save names slots.
  pub fn get_key_space(&self) -> &dyn StateKeySpace {
    &self.slots
  }

  /// Returns whether a slot takes items of the equip type `name`.
  pub(crate) fn is_taken(&self, name: &str) -> bool {
    self
      .iter()
      .any(|(_, slot)| slot.takes.iter().any(|taken| taken.get_name() == name))
  }
}

impl Serialize for SlotDefinitions {
  /// Writes each slot under its name, in their order.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.slots.serialize(serializer)
  }
}
