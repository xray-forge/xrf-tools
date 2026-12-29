use xrf_collections::{HashMap, HashSet};
use xrf_game_inventory::ItemPart;
use xrf_game_movement::LadderPart;
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectSchedule, ObjectTrader, ObjectVisual, PlacementKey};
use xrf_game_volumes::VolumePart;

/// Parts of placements, which only some objects have, each kind by placement key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacementParts {
  pub volumes: HashMap<PlacementKey, VolumePart>,
  pub ladders: HashMap<PlacementKey, LadderPart>,
  /// Smart terrains, which their own custom data configures.
  pub smart_terrains: HashSet<PlacementKey>,
  /// Hanging lamps to draw. The rest stand only in X-Ray's oldest renderer.
  pub lamps: HashSet<PlacementKey>,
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
  /// Objects that A-Life may update offline.
  pub schedules: HashMap<PlacementKey, ObjectSchedule>,
}
