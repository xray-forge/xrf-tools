use xrf_game_contract::{CreatureRequests, CreatureTypes};
use xrf_game_facts::{FactDefinitions, WorldFacts};
use xrf_game_inventory::InventoryMut;
use xrf_game_navigation::PatrolChangeContext;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_volumes::VolumeOccupants;
use xrf_game_world::{Online, RandomStreams, Store};

use crate::api::creature_spawner::CreatureSpawner;
use crate::api::script_combat_context::ScriptCombatContext;
use crate::api::script_effect_context::ScriptEffectContext;
use crate::api::script_logic_context::ScriptLogicContext;
use crate::api::script_movement_context::ScriptMovementContext;
use crate::api::script_navigation_context::ScriptNavigationContext;
use crate::callback::script_callbacks::ScriptCallbacks;
use crate::handler::handler_trace::HandlerTrace;
use crate::hooks::script_hooks::ScriptHooks;
use crate::store::script_stores::ScriptStores;

/// Parts of the game lent to scripts for one yield. Scripts reach nothing else of the game.
pub struct ScriptContext<'w> {
  pub objects: &'w mut ObjectRegistry,
  pub player: ObjectId,
  pub facts: &'w mut WorldFacts,
  pub fact_definitions: &'w FactDefinitions,
  pub logic: ScriptLogicContext<'w>,
  pub volumes: &'w VolumeOccupants,
  pub random: &'w mut RandomStreams,
  pub stores: &'w mut ScriptStores,
  pub movement: ScriptMovementContext<'w>,
  /// Requests to creatures, each taken by its system's next step.
  pub requests: &'w mut Store<CreatureRequests, Online>,
  pub combat: ScriptCombatContext<'w>,
  pub effects: ScriptEffectContext<'w>,
  pub navigation: ScriptNavigationContext<'w>,
  /// Functions scripts set on objects.
  pub callbacks: &'w mut ScriptCallbacks,
  pub hooks: &'w ScriptHooks,
  pub handler_trace: &'w mut HandlerTrace,
  /// Type of each creature by entity, by which scripts tell what an object is.
  pub creature_types: &'w CreatureTypes,
  /// Inventories of every owner, with the definitions of the items that scripts can create.
  pub inventory: InventoryMut<'w>,
  pub creature_spawner: Box<dyn CreatureSpawner + 'w>,
  pub tick: u64,
  /// Tick from which the systems act on what is asked now: the next one within a step, and the coming one between two.
  pub effective_tick: u64,
}

impl ScriptContext<'_> {
  /// Returns what the start or the end of a patrol walk takes.
  pub(crate) fn get_patrol_context(&mut self) -> PatrolChangeContext<'_> {
    PatrolChangeContext {
      config: self.navigation.config,
      patrols: self.navigation.patrols,
      stores: &mut *self.navigation.stores,
      objects: &*self.objects,
      player: self.player,
      tick: self.tick,
    }
  }
}
