use xrf_collections::OrderedMap;
use xrf_game_attributes::{AttributeRegistry, CreatureAttributes};
use xrf_game_contract::{ProjectileLaunch, Shot, SoundCue, Strike, ViewState, WeaponCommand};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RandomStreams, Store};

use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event::WeaponEvent;
use crate::hooks::weapon_hooks::WeaponHooks;
use crate::inventory::holder_inventory::HolderInventory;
use crate::state::weapon_stores::WeaponStores;

/// Data that a step of the weapons reads and writes, with the events, sounds, shots, launches and strikes it produces.
pub struct WeaponsContext<'a> {
  pub configs: &'a WeaponConfigs,
  /// Attributes of the game, among them those of firearms.
  pub attributes: &'a AttributeRegistry,
  /// Attribute rows of the holders, whose timed effects may modify a firearm.
  pub attribute_rows: &'a Store<CreatureAttributes, Online>,
  /// Multiplier of the hit power of the player's shots and strikes.
  pub damage_dealt: f32,
  pub player: ObjectId,
  /// Commands for each creature in this step, in order. Commands to a creature that is no holder are ignored.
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
  pub launches: &'a mut Vec<ProjectileLaunch>,
  pub strikes: &'a mut Vec<Strike>,
}
