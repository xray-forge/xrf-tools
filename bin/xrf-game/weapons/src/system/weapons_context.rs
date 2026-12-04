use xrf_game_hooks::HookRegistry;
use xrf_game_inventory::Inventory;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_sound::SoundCue;

use crate::event::weapon_event::WeaponEvent;

/// What a weapons step reads and writes besides its own state: the registry's weapon, item and ammo rows, the inventory
/// placing the player's boxes, the hook points, and the events and sounds it hands on.
pub struct WeaponsContext<'a> {
  pub objects: &'a mut ObjectRegistry,
  pub inventory: &'a mut Inventory,
  pub player: ObjectId,
  pub hooks: &'a HookRegistry,
  pub events: &'a mut Vec<WeaponEvent>,
  pub cues: &'a mut Vec<SoundCue>,
}
