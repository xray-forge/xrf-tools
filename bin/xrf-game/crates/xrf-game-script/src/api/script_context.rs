use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_behaviour::CreatureStaggerDefinition;
use xrf_game_contract::{CreatureIntent, CreatureRequests, CreatureTypes};
use xrf_game_facts::{FactDefinitions, WorldFacts};
use xrf_game_inventory::{InventoryConfig, InventoryStores, ItemDefinitions};
use xrf_game_movement::CharacterBody;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_volumes::VolumeOccupants;
use xrf_game_world::{Online, Persistent, RandomStreams, Store};

use crate::callback::script_callbacks::ScriptCallbacks;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::hooks::script_hooks::ScriptHooks;
use crate::logic::logic_event::LogicEvent;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;
use crate::store::script_stores::ScriptStores;

/// Parts of the game lent to scripts for one yield. Scripts reach nothing else of the game.
pub struct ScriptContext<'w> {
  pub objects: &'w mut ObjectRegistry,
  pub player: ObjectId,
  pub facts: &'w mut WorldFacts,
  pub fact_definitions: &'w FactDefinitions,
  pub state_machines: &'w mut WorldStateMachines,
  pub state_machine_definitions: &'w StateMachineDefinitions,
  pub rule_definitions: &'w RuleDefinitions,
  pub event_definitions: &'w EventDefinitions,
  /// Events emitted for the logic of the next tick.
  pub emitted_events: &'w mut Vec<LogicEvent>,
  pub volumes: &'w VolumeOccupants,
  pub random: &'w mut RandomStreams,
  pub stores: &'w mut ScriptStores,
  /// Intents and bodies of creatures, which tell where each faces.
  pub intents: &'w Store<CreatureIntent, Online>,
  pub character_bodies: &'w Store<CharacterBody, Online>,
  /// Stagger settings of creatures, by entity.
  pub staggers: &'w BTreeMap<EntityName, Arc<CreatureStaggerDefinition>>,
  /// Requests to creatures, each taken by its system's next step.
  pub requests: &'w mut Store<CreatureRequests, Online>,
  /// Creatures taken to no health outside a hit, with the tick; the next health step reports their deaths.
  pub killed: &'w mut Store<u64, Persistent>,
  /// Functions scripts set on objects.
  pub callbacks: &'w mut ScriptCallbacks,
  pub hooks: &'w ScriptHooks,
  /// Type of each creature by entity, which picks the guards and listeners of an object.
  pub creature_types: &'w CreatureTypes,
  /// Definitions of the objects scripts can create.
  pub items: &'w ItemDefinitions,
  pub inventory_config: &'w InventoryConfig,
  pub inventory_stores: &'w mut InventoryStores,
  pub tick: u64,
}
