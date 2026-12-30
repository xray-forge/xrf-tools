use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionLoader;

use crate::slot::equip_type_definition::EquipTypeDefinition;
use crate::slot::slot_definition::SlotDefinition;

/// Slots of a tree's definitions, in their order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SlotDefinitions {
  slots: Vec<(String, SlotDefinition)>,
}

impl SlotDefinitions {
  /// Creates the table of `slots`, by name.
  pub fn new(slots: BTreeMap<String, SlotDefinition>) -> Self {
    let mut slots: Vec<(String, SlotDefinition)> = slots.into_iter().collect();

    // The names are in order already, and the sort keeps them so where slots share a place.
    slots.sort_by_key(|(_, slot)| slot.order);

    Self { slots }
  }

  /// Reads every slot and equip type of `loader`.
  ///
  /// It is a failure for a slot to take nothing, and to fill from an equip type that it does not take.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    // An equip type is its name alone, which the references to it are checked against.
    loader.read::<EquipTypeDefinition>();

    let slots: BTreeMap<String, SlotDefinition> = loader.read::<SlotDefinition>();

    for (name, slot) in &slots {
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
    }

    Self::new(slots)
  }

  /// Returns each slot with its name, in their order.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &SlotDefinition)> {
    self.slots.iter().map(|(name, slot)| (name.as_str(), slot))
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
    serializer.collect_map(self.iter())
  }
}
