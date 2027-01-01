use std::sync::Arc;

use xrf_game_config::ConfigSource;
use xrf_game_contract::CreatureType;
use xrf_game_inventory::InventoryMut;
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_relations::FactionId;
use xrf_game_script::{CreatureSpawner, SpawnError};
use xrf_game_simulation::{CharacterHooks, SimulationCharacters, SimulationCreature};
use xrf_game_world::{Persistent, Store};
use xrf_physics::PhysicsWorld;

use crate::spawn::faction_assignment::FactionAssignment;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_supplies::GameSupplies;
use crate::state::game_static_data::GameStaticData;

/// Creation of creatures in play for scripts, from the parts of the state that make one.
pub(crate) struct GameCreatureSpawner<'a> {
  pub(crate) static_data: &'a GameStaticData,
  pub(crate) character_hooks: &'a CharacterHooks,
  pub(crate) custom_data: &'a mut GameCustomData,
  /// Faction of each person and squad.
  pub(crate) factions: &'a mut Store<FactionId, Persistent>,
  /// Seed of the game, by which characters and supplies are drawn.
  pub(crate) seed: u64,
  pub(crate) tick: u64,
}

impl GameCreatureSpawner<'_> {
  /// Completes the created object `id` as a creature of the section `creature` was read from, as for every creature
  /// made in play.
  ///
  /// [`SimulationCreature::make`] sets its visual and picks a stalker's character from the game seed, and
  /// [`FactionAssignment`] gives it its faction. [`GameSupplies`] then gives it its supplies, as
  /// `CALifeSimulatorBase::spawn_item` calls `spawn_supplies`; they come online with it. Returns an issue for each
  /// character, faction or supply that could not be made.
  pub(crate) fn complete_creature(
    &mut self,
    objects: &mut ObjectRegistry,
    inventory: &mut InventoryMut<'_>,
    id: ObjectId,
    creature: &SimulationCreature,
  ) -> Vec<String> {
    let picker: SimulationCharacters<'_> = SimulationCharacters {
      characters: &self.static_data.characters,
      hooks: self.character_hooks,
      creature_types: &self.static_data.creature_types,
      engine: self.static_data.engine,
      seed: self.seed,
    };
    let mut issues: Vec<String> = creature.make(objects, id, &picker).err().into_iter().collect();
    let assignment: FactionAssignment<'_> = FactionAssignment {
      relations: &self.static_data.relations,
      entities: &self.static_data.entities,
      characters: &self.static_data.characters,
    };

    match assignment.find(objects, id, None) {
      Ok(Some(faction)) => {
        self.factions.insert(id, faction, self.tick);
      }
      Ok(None) => {}
      Err(name) => issues.push(format!(
        "its character is of '{name}' and it gets no faction: {}",
        FactionAssignment::describe_undeclared(name)
      )),
    }

    let mut supplies: GameSupplies<'_> = GameSupplies {
      characters: &self.static_data.characters,
      custom_data: &mut *self.custom_data,
      graph: &self.static_data.graph,
      seed: self.seed,
    };
    let (_, supply_issues): (usize, Vec<String>) = supplies.give_one(objects, inventory, id);

    issues.extend(supply_issues);
    issues
  }

  /// Returns the config of a creature of `entity`, from its section of `system.ltx`, which must name a visual.
  fn read_creature(&self, entity: &EntityName) -> Result<SimulationCreature, SpawnError> {
    let configs: &Arc<dyn ConfigSource> = self.static_data.configs.as_ref().ok_or(SpawnError::NoConfigs)?;
    let creature: SimulationCreature = self
      .static_data
      .entities
      .read_creature(entity, &**configs)
      .ok_or_else(|| SpawnError::NoSection { entity: entity.clone() })?;

    if creature.visual.is_none() {
      return Err(SpawnError::NoVisual { entity: entity.clone() });
    }

    Ok(creature)
  }
}

impl CreatureSpawner for GameCreatureSpawner<'_> {
  /// It is named and switched as X-Ray does for an object created by `alife():create`, then completed by
  /// [`Self::complete_creature`]. Its body is made at the next body step.
  fn spawn(
    &mut self,
    objects: &mut ObjectRegistry,
    inventory: &mut InventoryMut<'_>,
    entity: &EntityName,
    place: ObjectPlace,
  ) -> Result<ObjectId, SpawnError> {
    if !matches!(
      self.static_data.creature_types.get(entity),
      Some(CreatureType::Monster | CreatureType::Stalker)
    ) {
      return Err(SpawnError::NotCreature { entity: entity.clone() });
    }

    if !PhysicsWorld::is_in_frame(place.position) {
      return Err(SpawnError::OutsidePhysics {
        position: place.position,
      });
    }

    let creature: SimulationCreature = self.read_creature(entity)?;
    let id: ObjectId = objects.create_in_play(entity, place).ok_or(SpawnError::NoFreeId)?;

    for issue in self.complete_creature(objects, inventory, id, &creature) {
      log::warn!("Spawned '{entity}' {id}: {issue}");
    }

    objects.bring_online(id, self.tick);

    Ok(id)
  }
}
