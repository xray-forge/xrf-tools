use xrf_collections::OrderedMap;
use xrf_game_contract::{Difficulty, Shot, SoundCue, ViewState, WeaponCommand};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RandomStreams, Store};

use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event::WeaponEvent;
use crate::hooks::weapon_hooks::WeaponHooks;
use crate::inventory::holder_inventory::HolderInventory;
use crate::state::weapon_stores::WeaponStores;

/// What a firearms step reads and writes: the configs, the game's difficulty and the player whose shots it picks the
/// hit power of, the commands given, the firearms' stores, the views recoil turns, the registry's weapon, item and ammo
/// rows, the game's random streams, the holders' inventory (their hands, what they carry and the boxes made for them),
/// the hooks, and the events, sounds and shots it hands on.
pub struct WeaponsContext<'a> {
  pub configs: &'a WeaponConfigs,
  pub difficulty: Difficulty,
  pub player: ObjectId,
  /// The commands each creature is given this step, in order; those to a creature that is no holder go nowhere.
  pub commands: &'a OrderedMap<ObjectId, Vec<WeaponCommand>>,
  pub stores: &'a mut WeaponStores,
  pub views: &'a mut Store<ViewState, Online>,
  pub objects: &'a mut ObjectRegistry,
  pub random: &'a mut RandomStreams,
  pub inventory: &'a mut dyn HolderInventory,
  pub hooks: &'a WeaponHooks,
  pub events: &'a mut Vec<WeaponEvent>,
  pub cues: &'a mut Vec<SoundCue>,
  pub shots: &'a mut Vec<Shot>,
}
