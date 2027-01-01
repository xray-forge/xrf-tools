use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_graph::{GraphVertexId, LevelId, WorldGraph};
use xrf_game_serialization::{StateKeyChanges, StateSerialize};

use crate::id::id_map::IdMap;
use crate::id::object_id::ObjectId;
use crate::id::object_ids::ObjectIds;
use crate::id::object_table::ObjectTable;
use crate::placement::placement::Placement;
use crate::placement::placements::Placements;
use crate::placement::story_id::StoryId;
use crate::record::entity_name::EntityName;
use crate::record::object_ammo::ObjectAmmo;
use crate::record::object_box::ObjectBox;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_group::ObjectGroup;
use crate::record::object_item::ObjectItem;
use crate::record::object_member::ObjectMember;
use crate::record::object_online::ObjectOnline;
use crate::record::object_place::ObjectPlace;
use crate::record::object_record::ObjectRecord;
use crate::record::object_schedule::ObjectSchedule;
use crate::record::object_switching::ObjectSwitching;
use crate::record::object_trader::ObjectTrader;
use crate::record::object_visual::ObjectVisual;
use crate::record::object_weapon::ObjectWeapon;
use crate::registry::object_keys::ObjectKeys;
use crate::registry::object_lifecycle::ObjectLifecycle;
use crate::registry::object_release::ObjectRelease;

mod object_registry_groups;
mod object_registry_holders;
mod object_registry_places;
mod object_registry_rows;
mod object_registry_switching;

/// Game objects as tables keyed by id, X-Ray's object registry and the one store all systems share.
///
/// Beside the records it holds concern tables, used characters, online and teleport tables, and the level and holder
/// relations with their indexes. A system that needs more adds a table, not a record field. Rows and relations change
/// only through the registry's methods, which keep tables, indexes and counts consistent; only schedule rows change in
/// place.
///
/// The digest covers every table and index in id order, so an index out of sync shows. A save keeps the tables, and a
/// load rebuilds the level and key indexes.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
#[state(rebuild = "rebuild")]
pub struct ObjectRegistry {
  /// Record of every object; a save without records is refused.
  #[state(required)]
  records: IdMap<ObjectRecord>,
  creatures: IdMap<ObjectCreature>,
  ammo: IdMap<ObjectAmmo>,
  items: IdMap<ObjectItem>,
  weapons: IdMap<ObjectWeapon>,
  /// Magazine of the second attack built into a weapon, with rows only for those once loaded.
  secondary_weapons: IdMap<ObjectWeapon>,
  boxes: IdMap<ObjectBox>,
  schedules: IdMap<ObjectSchedule>,
  groups: IdMap<ObjectGroup>,
  members: IdMap<ObjectMember>,
  traders: IdMap<ObjectTrader>,
  visuals: IdMap<ObjectVisual>,
  /// Specific characters handed out by picks (`CSpecificCharacterRegistry`), which class picks skip. A character stays
  /// when its trader is released and is freed only when the trader gets another.
  used_characters: BTreeSet<String>,
  /// Online objects, at most a few thousand, so per-frame walks visit only them.
  online: ObjectTable<ObjectOnline>,
  /// Teleport count per object since creation or insertion, with rows only for teleported objects. Dense, because every
  /// online object's count is read each tick.
  teleports: IdMap<u64>,
  /// Cuts among each object's teleports, with rows only for objects cut.
  cuts: IdMap<u64>,
  /// Graph level of each object on one.
  levels: IdMap<LevelId>,
  /// Holder of each held object.
  parents: IdMap<ObjectId>,
  /// Held objects of each holder in insertion order.
  ///
  /// Saved rather than rebuilt from `parents`, whose id order would lose the insertion order and change the digest.
  children: IdMap<Vec<ObjectId>>,
  /// Objects on each level in id order, the index of `levels`.
  #[state(derived = "the index of `levels`, rebuilt from it after a load")]
  on_level: BTreeMap<LevelId, BTreeSet<ObjectId>>,
  /// Objects by placement key and by story id, the index of `records`.
  #[state(derived = "the index of the names in `records`, rebuilt from them after a load")]
  keys: ObjectKeys,
  ids: ObjectIds,
  /// Changes to objects since the game state last took them.
  #[state(
    transient = "taken and handed on within the step or command that wrote it, telling nothing the tables do not"
  )]
  lifecycle: ObjectLifecycle,
}

impl ObjectRegistry {
  /// Rebuilds what a save leaves out: the level index from `levels`, the key index from `records`, and the reserved
  /// slot of every record.
  ///
  /// Reserving keeps a missing or stale allocator from handing out a slot in use. A complete save is unchanged by it.
  fn rebuild(&mut self) {
    let mut on_level: BTreeMap<LevelId, BTreeSet<ObjectId>> = BTreeMap::new();

    for (id, level) in self.levels.iter() {
      on_level.entry(*level).or_default().insert(id);
    }

    self.on_level = on_level;
    self.keys = ObjectKeys::of_records(&self.records);

    for (id, _) in self.records.iter() {
      self.ids.reserve(id);
    }
  }
}

impl ObjectRegistry {
  /// Creates a new game's objects from `placements`, all offline, with ids in the order of their keys. They have
  /// records alone.
  pub fn of_placements(placements: &Placements) -> Self {
    let mut registry: Self = Self::default();

    for (id, placement) in (0..=u32::MAX).map(ObjectId::of_index).zip(placements.iter()) {
      registry.insert(id, ObjectRecord::of_placement(placement), Some(placement.level));
    }

    registry
  }

  /// Inserts `record` at `id` on `level`, offline and unheld, as new games and saves do; `false` when the slot is
  /// taken, or another object has its placement key or story id.
  pub fn insert(&mut self, id: ObjectId, record: ObjectRecord, level: Option<LevelId>) -> bool {
    if self.records.find_in_slot(id.get_index()).is_some() || self.keys.is_taken(&record) {
      return false;
    }

    self.ids.reserve(id);
    self.keys.add(id, &record);
    self.records.insert(id, record);
    self.place_on(id, level);

    true
  }

  /// Creates an object of `entity` at `place`, as `alife():create` does; `None` once all slots are
  /// used or retired.
  ///
  /// It has no placement and no story id, is named by entity and slot, switches by distance, and starts offline and
  /// unheld. The caller sets its concern rows.
  pub fn create_in_play(&mut self, entity: &EntityName, place: ObjectPlace) -> Option<ObjectId> {
    self.create_made(entity, place, ObjectSwitching::ByDistance, false)
  }

  /// Creates an object of `entity` at `place` for as long as its level is played, such as a thrown grenade; `None` once
  /// all slots are used or retired.
  ///
  /// It is as one of [`Self::create_in_play`], but stays online however far the player goes.
  pub fn create_in_level(&mut self, entity: &EntityName, place: ObjectPlace) -> Option<ObjectId> {
    self.create_made(entity, place, ObjectSwitching::AlwaysOnline, true)
  }

  /// Creates an object that no placement put there, named by its entity and slot.
  fn create_made(
    &mut self,
    entity: &EntityName,
    place: ObjectPlace,
    switching: ObjectSwitching,
    is_level_scoped: bool,
  ) -> Option<ObjectId> {
    let id: ObjectId = self.create(
      ObjectRecord {
        entity: entity.clone(),
        name: String::new(),
        position: place.position,
        direction: place.direction,
        game_vertex: place.game_vertex,
        placement: None,
        story_id: None,
        switching,
        is_level_scoped,
      },
      place.level,
    )?;

    // The name holds the slot, so it is set once the id is known.
    self.set_name(id, ObjectRecord::name_created(entity, id));

    Some(id)
  }

  /// Creates `record` on `level` under the next id, offline, unheld and with no teleports; `None` once all slots are
  /// used or retired, or when another object has its placement key or story id.
  pub fn create(&mut self, record: ObjectRecord, level: Option<LevelId>) -> Option<ObjectId> {
    if self.keys.is_taken(&record) {
      return None;
    }

    let id: ObjectId = self.ids.take()?;

    self.keys.add(id, &record);
    self.records.insert(id, record);
    self.place_on(id, level);
    self.lifecycle.add_created(id);

    Some(id)
  }

  /// Creates the object of `placement` for as long as its level is played, as [`Self::create`] does. It has a record
  /// alone.
  pub fn create_level_object(&mut self, placement: &Placement) -> Option<ObjectId> {
    let record: ObjectRecord = ObjectRecord {
      is_level_scoped: true,
      ..ObjectRecord::of_placement(placement)
    };

    self.create(record, Some(placement.level))
  }

  /// Releases the objects that exist only while their level is played, as [`Self::release`] does.
  pub fn release_level_objects(&mut self) {
    let ids: Vec<ObjectId> = self
      .records
      .iter()
      .filter(|(_, record)| record.is_level_scoped)
      .map(|(id, _)| id)
      .collect();

    for id in ids {
      let _: ObjectRelease = self.release(id);
    }
  }

  /// Releases `id` and everything it holds, as `CALifeSimulatorBase::release` does, and returns the released objects;
  /// none for an unknown object.
  ///
  /// Each leaves its holder and squad, the members of a released squad leave it, and all their rows are removed. The
  /// lifecycle tells once of each item that leaves a holder, and of the creatures released alive. The slots are reused
  /// at the next generation.
  pub fn release(&mut self, id: ObjectId) -> ObjectRelease {
    if !self.records.contains(id) {
      return ObjectRelease::default();
    }

    if self.parents.contains(id) {
      self.set_parent(id, None);
    } else {
      // Nothing held it, so all it carries leaves the object itself.
      for child in self.get_children(id).to_vec() {
        self.tell_transfer(child, Some(id), None);
      }
    }

    let mut pending: Vec<ObjectId> = vec![id];
    let mut released: Vec<ObjectId> = Vec::new();

    while let Some(id) = pending.pop() {
      if let Some(children) = self.children.remove(id) {
        pending.extend(children);
      }

      if self.is_alive(id) {
        self.lifecycle.add_life_change(id);
      }

      self.leave_group(id);
      self.place_on(id, None);
      self.forget(id);
      self.lifecycle.add_released(id);
      released.push(id);
    }

    ObjectRelease::new(released)
  }

  pub fn get_records(&self) -> &IdMap<ObjectRecord> {
    &self.records
  }

  /// Returns the object made from the placement `key`; `None` for an unknown key or a released object.
  pub fn find_by_placement(&self, key: &str) -> Option<ObjectId> {
    self.keys.find_placement(key)
  }

  /// Returns the object that scripts know as `story_id`; `None` for an unknown id or a released object.
  pub fn find_by_story_id(&self, story_id: &str) -> Option<ObjectId> {
    self.keys.find_story_id(story_id)
  }

  /// Names `id` for scripts; `false`, changing nothing, when it does not exist or has a story id, or another object has
  /// this one.
  pub fn set_story_id(&mut self, id: ObjectId, story_id: StoryId) -> bool {
    if self.records.get(id).is_none_or(|record| record.story_id.is_some()) || !self.keys.add_story_id(id, &story_id) {
      return false;
    }

    if let Some(record) = self.records.get_mut(id) {
      record.story_id = Some(story_id);
    }

    true
  }

  /// Fits objects read from a save to `graph`, whose levels may have changed since as `changes` tells, and returns the
  /// number of objects that got another graph vertex.
  ///
  /// An object on a changed level takes the vertex nearest to it there, and one whose level is gone takes none.
  pub fn reconcile(&mut self, graph: &WorldGraph, changes: &StateKeyChanges) -> usize {
    let changed: BTreeSet<LevelId> = changes
      .iter(LevelId::SPACE)
      .filter_map(|name| graph.find_level(name))
      .map(|level| level.id)
      .collect();
    let moved: Vec<(ObjectId, Option<GraphVertexId>)> = self
      .records
      .iter()
      .filter(|(_, record)| record.game_vertex.is_some())
      .filter_map(|(id, record)| match self.get_level(id) {
        Some(level) if !changed.contains(&level) => None,
        level => Some((
          id,
          level.and_then(|level| graph.find_nearest_on_level(level, record.position)),
        )),
      })
      .filter(|(id, vertex)| {
        self
          .records
          .get(*id)
          .is_some_and(|record| record.game_vertex != *vertex)
      })
      .collect();

    for (id, vertex) in &moved {
      if let Some(record) = self.records.get_mut(*id) {
        record.game_vertex = *vertex;
      }
    }

    moved.len()
  }

  /// Makes `id` an object of another `entity`; `false` when it does not exist. Its rows stay as they are.
  pub fn set_entity(&mut self, id: ObjectId, entity: EntityName) -> bool {
    let Some(record) = self.records.get_mut(id) else {
      return false;
    };

    record.entity = entity;

    true
  }

  /// Renames `id`; `false` when it does not exist.
  pub fn set_name(&mut self, id: ObjectId, name: String) -> bool {
    let Some(record) = self.records.get_mut(id) else {
      return false;
    };

    record.name = name;

    true
  }

  /// Returns the object whose raw id is `raw`, as a console line or a recording names one; `None` when there is none.
  pub fn find_by_raw(&self, raw: u64) -> Option<ObjectId> {
    ObjectId::of_raw(raw).filter(|id| self.records.contains(*id))
  }

  /// Returns the entity `id` is made from; `None` when it does not exist.
  pub fn get_entity(&self, id: ObjectId) -> Option<&EntityName> {
    self.records.get(id).map(|record| &record.entity)
  }

  /// Returns the changes to objects since the lifecycle was last taken.
  pub fn get_lifecycle(&self) -> &ObjectLifecycle {
    &self.lifecycle
  }

  /// Takes the changes to objects since the last take.
  pub fn take_lifecycle(&mut self) -> ObjectLifecycle {
    std::mem::take(&mut self.lifecycle)
  }

  /// Forgets the objects created and the changes of holders and lives since the last take. A new game is made with its
  /// objects there, its items held and its creatures alive, which is no change in play.
  pub fn forget_creation(&mut self) {
    self.lifecycle.forget_creation();
  }

  /// Removes every row of released `id`. Every table is named, so a new one does not compile until its release is
  /// handled.
  fn forget(&mut self, id: ObjectId) {
    let Self {
      records,
      creatures,
      ammo,
      items,
      weapons,
      secondary_weapons,
      boxes,
      schedules,
      groups,
      members,
      traders,
      visuals,
      // Stays used after the trader's release, as in X-Ray's registry.
      used_characters: _,
      online,
      teleports,
      cuts,
      // Cleared by `place_on` and by the walk in `release`, which keep the indexes consistent.
      levels: _,
      on_level: _,
      children: _,
      keys,
      parents,
      ids,
      // Written by `release`.
      lifecycle: _,
    } = self;

    if let Some(group) = groups.remove(id) {
      for member in group.members {
        members.remove(member);
      }
    }

    if let Some(record) = records.remove(id) {
      keys.remove(&record);
    }

    parents.remove(id);
    creatures.remove(id);
    ammo.remove(id);
    items.remove(id);
    weapons.remove(id);
    secondary_weapons.remove(id);
    boxes.remove(id);
    traders.remove(id);
    visuals.remove(id);
    schedules.remove(id);
    online.remove(id);
    teleports.remove(id);
    cuts.remove(id);
    ids.release(id);
  }
}
