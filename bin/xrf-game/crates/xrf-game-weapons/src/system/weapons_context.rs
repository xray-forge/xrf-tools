use xrf_game_hooks::HookRegistry;
use xrf_game_inventory::Inventory;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_sound::SoundCue;
use xrf_game_world::RandomStreams;

use crate::event::view_kick::ViewKick;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_shot::WeaponShot;
use crate::system::weapon_shooter::WeaponShooter;

/// What a weapons step reads and writes besides its own state: the registry's weapon, item and ammo rows, the game's
/// random streams, the inventory placing the player's boxes, how the player moves, the hook points, and the events,
/// sounds, shots and view kicks it hands on.
pub struct WeaponsContext<'a> {
  pub objects: &'a mut ObjectRegistry,
  pub random: &'a mut RandomStreams,
  pub inventory: &'a mut Inventory,
  pub player: ObjectId,
  pub shooter: WeaponShooter,
  pub hooks: &'a HookRegistry,
  pub events: &'a mut Vec<WeaponEvent>,
  pub cues: &'a mut Vec<SoundCue>,
  pub shots: &'a mut Vec<WeaponShot>,
  pub kicks: &'a mut Vec<ViewKick>,
}
