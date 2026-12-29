use xrf_collections::HashMap;
use xrf_game_inventory::ItemPart;
use xrf_game_movement::LadderPart;
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectTrader, ObjectVisual, PlacementKey};
use xrf_game_volumes::VolumePart;

use crate::spawn::placement::placement_definition::PlacementDefinition;

/// Parts of placements, which only some objects have, each kind by placement key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacementParts {
  pub volumes: HashMap<PlacementKey, VolumePart>,
  pub ladders: HashMap<PlacementKey, LadderPart>,
  /// Models. An item without one has the model of its definition.
  pub visuals: HashMap<PlacementKey, ObjectVisual>,
  /// How items differ from a new one of their definition.
  pub items: HashMap<PlacementKey, ItemPart>,
  /// Inventory boxes.
  pub boxes: HashMap<PlacementKey, ObjectBox>,
  /// Creatures, the actor among them.
  pub creatures: HashMap<PlacementKey, ObjectCreature>,
  /// Creatures with a specific character, picked from the profile when none is named.
  pub traders: HashMap<PlacementKey, ObjectTrader>,
}

impl PlacementParts {
  /// Adds the parts that `definition` gives the object placed as `key`.
  pub(crate) fn add(&mut self, key: &PlacementKey, definition: &PlacementDefinition) {
    if let Some(volume) = &definition.volume {
      self.volumes.insert(key.clone(), volume.create_part());
    }

    if let Some(ladder) = definition.ladder {
      self.ladders.insert(key.clone(), ladder);
    }

    if let Some(visual) = definition.visual.as_deref().and_then(ObjectVisual::of_name) {
      self.visuals.insert(key.clone(), visual);
    }

    if definition.item != ItemPart::default() {
      self.items.insert(key.clone(), definition.item.clone());
    }
  }
}
