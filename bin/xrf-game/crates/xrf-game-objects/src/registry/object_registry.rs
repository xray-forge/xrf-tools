use std::slice::Iter;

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
use crate::record::object_character::ObjectCharacter;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_group::ObjectGroup;
use crate::record::object_item::ObjectItem;
use crate::record::object_magazine::ObjectMagazine;
use crate::record::object_member::ObjectMember;
use crate::record::object_online::ObjectOnline;
use crate::record::object_place::ObjectPlace;
use crate::record::object_record::ObjectRecord;
use crate::record::object_schedule::ObjectSchedule;
use crate::record::object_schedule_kind::ObjectScheduleKind;
use crate::record::object_switching::ObjectSwitching;
use crate::record::object_trader::ObjectTrader;
use crate::record::object_visual::ObjectVisual;
use crate::record::object_weapon::ObjectWeapon;
use crate::registry::object_keys::ObjectKeys;
use crate::registry::object_lifecycle::ObjectLifecycle;
use crate::registry::object_release::ObjectRelease;
use crate::registry::object_transfer::ObjectTransfer;
use crate::teleport::object_teleports::ObjectTeleports;
use crate::teleport::teleport_cause::TeleportCause;
use crate::teleport::teleport_kind::TeleportKind;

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
  /// Minimum health for offline updates (`EPS_L` in `CSE_ALifeMonsterAbstract::need_update`); going offline only needs
  /// health above zero.
  const UPDATED_HEALTH: f32 = 0.0001;

  /// Creates a new game's objects from `placements`, all offline, with ids in the order of their keys. They have
  /// records alone.
  pub fn of_placements(placements: &Placements) -> Self {
    let mut registry: Self = Self::default();

    for (id, placement) in (0..=u32::MAX).map(ObjectId::of_index).zip(placements.iter()) {
      registry.insert(id, ObjectRecord::of_placement(placement), Some(placement.level));
    }

    registry
  }

  /// Returns the schedule table: stalkers, monsters, smart terrains and squads A-Life may update offline.
  pub fn get_schedules(&self) -> &IdMap<ObjectSchedule> {
    &self.schedules
  }

  /// Returns the schedule table mutably, to change row values.
  pub fn get_schedules_mut(&mut self) -> &mut IdMap<ObjectSchedule> {
    &mut self.schedules
  }

  /// Sets `id`'s schedule row; `false` when it does not exist.
  pub fn set_schedule(&mut self, id: ObjectId, schedule: ObjectSchedule) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    self.schedules.insert(id, schedule);

    true
  }

  /// Sets how `id` switches online and offline; `false` when it does not exist.
  pub fn set_switching(&mut self, id: ObjectId, switching: ObjectSwitching) -> bool {
    let Some(record) = self.records.get_mut(id) else {
      return false;
    };

    record.switching = switching;

    true
  }

  /// Returns whether A-Life updates `id` offline now.
  ///
  /// The object must have a schedule row, be offline and be in no squad. A creature must also be alive and directly
  /// controlled, and a smart terrain directly controlled. The answer is read from the tables each time, so it cannot
  /// drift as X-Ray's schedule registry does.
  pub fn needs_update(&self, id: ObjectId) -> bool {
    let Some(schedule) = self.schedules.get(id) else {
      return false;
    };

    if self.is_online(id) || self.members.contains(id) {
      return false;
    }

    match schedule.kind {
      ObjectScheduleKind::Group => true,
      ObjectScheduleKind::SmartTerrain => schedule.direct_control,
      ObjectScheduleKind::Creature => {
        schedule.direct_control
          && self
            .creatures
            .get(id)
            .is_some_and(|creature| creature.health > Self::UPDATED_HEALTH)
      }
    }
  }

  /// Returns the creatures table: stalkers, monsters and the actor.
  pub fn get_creatures(&self) -> &IdMap<ObjectCreature> {
    &self.creatures
  }

  /// Returns whether `id` is a living creature; `false` also for an object without a creature row.
  pub fn is_alive(&self, id: ObjectId) -> bool {
    self.creatures.get(id).is_some_and(ObjectCreature::is_alive)
  }

  /// Sets `id`'s creature row; `false` when it does not exist. The lifecycle tells when the
  /// creature dies or comes to life.
  pub fn set_creature(&mut self, id: ObjectId, creature: ObjectCreature) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    if creature.is_alive() != self.is_alive(id) {
      self.lifecycle.add_life_change(id);
    }

    self.creatures.insert(id, creature);

    true
  }

  /// Returns the ammo box table.
  pub fn get_ammo(&self) -> &IdMap<ObjectAmmo> {
    &self.ammo
  }

  /// Sets `id`'s ammo row; `false` when it does not exist.
  pub fn set_ammo(&mut self, id: ObjectId, ammo: ObjectAmmo) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    self.ammo.insert(id, ammo);

    true
  }

  /// Returns the inventory items table.
  pub fn get_items(&self) -> &IdMap<ObjectItem> {
    &self.items
  }

  /// Sets `id`'s item row; `false` when it does not exist.
  pub fn set_item(&mut self, id: ObjectId, item: ObjectItem) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    self.items.insert(id, item);

    true
  }

  /// Returns the inventory boxes table.
  pub fn get_boxes(&self) -> &IdMap<ObjectBox> {
    &self.boxes
  }

  /// Sets `id`'s box row; `false` when it does not exist.
  pub fn set_box(&mut self, id: ObjectId, row: ObjectBox) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    self.boxes.insert(id, row);

    true
  }

  /// Returns the weapons table.
  pub fn get_weapons(&self) -> &IdMap<ObjectWeapon> {
    &self.weapons
  }

  /// Sets `id`'s weapon row; `false` when it does not exist.
  pub fn set_weapon(&mut self, id: ObjectId, weapon: ObjectWeapon) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    self.weapons.insert(id, weapon);

    true
  }

  /// Returns the table of the second attacks built into weapons.
  pub fn get_secondary_weapons(&self) -> &IdMap<ObjectWeapon> {
    &self.secondary_weapons
  }

  /// Returns what is in `magazine`, or `None` for one that nothing was ever loaded in.
  pub fn get_magazine(&self, magazine: ObjectMagazine) -> Option<&ObjectWeapon> {
    let ObjectMagazine { item, is_secondary } = magazine;

    if is_secondary {
      self.secondary_weapons.get(item)
    } else {
      self.weapons.get(item)
    }
  }

  /// Sets what is in `magazine`; `false` when its item does not exist.
  pub fn set_magazine(&mut self, magazine: ObjectMagazine, row: ObjectWeapon) -> bool {
    let ObjectMagazine { item, is_secondary } = magazine;

    if !is_secondary {
      return self.set_weapon(item, row);
    }

    if !self.records.contains(item) {
      return false;
    }

    self.secondary_weapons.insert(item, row);

    true
  }

  /// Returns the traders table: stalkers, traders and the actor.
  pub fn get_traders(&self) -> &IdMap<ObjectTrader> {
    &self.traders
  }

  /// Sets `id`'s trader row; `false` when it does not exist.
  ///
  /// Its character is not marked used, since X-Ray counts only picks.
  pub fn set_trader(&mut self, id: ObjectId, trader: ObjectTrader) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    self.traders.insert(id, trader);

    true
  }

  /// Assigns `character` to trader `id` with its rank, reputation and visual (`set_specific_character`); `false`
  /// without a trader row.
  ///
  /// The character is marked used, and the previous one is freed.
  pub fn assign_character(&mut self, id: ObjectId, character: ObjectCharacter) -> bool {
    let Some(trader) = self.traders.get_mut(id) else {
      return false;
    };

    if let Some(previous) = trader.character.take() {
      self.used_characters.remove(&previous);
    }

    self.used_characters.insert(character.id.clone());
    trader.character = Some(character.id);
    trader.rank = character.rank;
    trader.reputation = character.reputation;

    if let Some(visual) = character.visual {
      self.visuals.insert(id, visual);
    }

    true
  }

  /// Returns the visuals table (`CSE_Visual`).
  pub fn get_visuals(&self) -> &IdMap<ObjectVisual> {
    &self.visuals
  }

  /// Sets `id`'s visual (`CSE_Visual::set_visual`); `false` when it does not exist.
  pub fn set_visual(&mut self, id: ObjectId, visual: ObjectVisual) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    self.visuals.insert(id, visual);

    true
  }

  /// Returns the characters handed out by picks, in id order.
  pub fn get_used_characters(&self) -> &BTreeSet<String> {
    &self.used_characters
  }

  /// Returns whether the state of `id` lets it go offline: a dead creature and an empty ammo box stay online
  /// (`can_switch_offline` of `CSE_ALifeCreatureAbstract` and `CSE_ALifeItemAmmo`).
  pub fn may_go_offline(&self, id: ObjectId) -> bool {
    self.creatures.get(id).is_none_or(ObjectCreature::is_alive) && self.ammo.get(id).is_none_or(|ammo| ammo.rounds != 0)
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

  /// Returns the graph level of `id`; `None` when off the graph or unknown.
  pub fn get_level(&self, id: ObjectId) -> Option<LevelId> {
    self.levels.get(id).copied()
  }

  /// Iterates objects on `level` in id order.
  pub fn get_level_objects(&self, level: LevelId) -> impl Iterator<Item = ObjectId> + '_ {
    self.on_level.get(&level).into_iter().flatten().copied()
  }

  /// Returns the object count on `level`.
  pub fn count_on_level(&self, level: LevelId) -> usize {
    self.on_level.get(&level).map_or(0, BTreeSet::len)
  }

  /// Returns the place of `id`, for partial updates (`ObjectPlace { position, ..place }`); `None` when unknown.
  pub fn get_place(&self, id: ObjectId) -> Option<ObjectPlace> {
    let record: &ObjectRecord = self.records.get(id)?;

    Some(ObjectPlace {
      position: record.position,
      direction: record.direction,
      level: self.get_level(id),
      game_vertex: record.game_vertex,
    })
  }

  /// Moves `id` to `place` along a path, so presentation may interpolate; `false` when unknown.
  ///
  /// Moving the first member of a squad also moves the squad, which keeps its own level. No teleport is counted.
  pub fn move_to(&mut self, id: ObjectId, place: ObjectPlace) -> bool {
    if !self.write_place(id, place) {
      return false;
    }

    if let Some(group) = self.find_led_group(id) {
      self.write_group_place(group, place);
    }

    true
  }

  /// Teleports `id` to `place` without a path; `false`, counting nothing, when unknown.
  ///
  /// The teleport is counted with the kind `cause` gives for the distance. Teleporting the first member of a squad also
  /// teleports the squad, which keeps its own level and counts the same kind.
  pub fn teleport_to(&mut self, id: ObjectId, place: ObjectPlace, cause: TeleportCause) -> bool {
    let Some(from) = self.records.get(id).map(|record| record.position) else {
      return false;
    };
    let kind: TeleportKind = cause.get_kind(from.distance(place.position));

    self.write_place(id, place);
    self.count_teleport(id, kind);

    if let Some(group) = self.find_led_group(id) {
      self.write_group_place(group, place);
      self.count_teleport(group, kind);
    }

    true
  }

  /// Returns the teleports of `id` since its creation or insertion; zero when never teleported or unknown.
  pub fn get_teleports(&self, id: ObjectId) -> ObjectTeleports {
    ObjectTeleports {
      count: self.teleports.get(id).copied().unwrap_or(0),
      cuts: self.cuts.get(id).copied().unwrap_or(0),
    }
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

  /// Returns the online table.
  pub fn get_online(&self) -> &ObjectTable<ObjectOnline> {
    &self.online
  }

  pub fn is_online(&self, id: ObjectId) -> bool {
    self.online.contains(id)
  }

  /// Returns the holder of `id`; `None` when unheld or unknown.
  pub fn get_parent(&self, id: ObjectId) -> Option<ObjectId> {
    self.parents.get(id).copied()
  }

  /// Returns the objects `id` holds, in insertion order.
  pub fn get_children(&self, id: ObjectId) -> &[ObjectId] {
    self.children.get(id).map_or(&[], Vec::as_slice)
  }

  /// Returns the objects `id` carries: those it holds, each followed by what it carries itself, in insertion order.
  pub fn iter_carried(&self, id: ObjectId) -> impl Iterator<Item = ObjectId> + '_ {
    let mut current: Iter<'_, ObjectId> = self.get_children(id).iter();
    // The rest of each level above. It stays empty, and so unallocated, where nothing held holds anything.
    let mut outer: Vec<Iter<'_, ObjectId>> = Vec::new();

    std::iter::from_fn(move || {
      loop {
        let Some(next) = current.next() else {
          current = outer.pop()?;

          continue;
        };
        let children: &[ObjectId] = self.get_children(*next);

        if !children.is_empty() {
          outer.push(std::mem::replace(&mut current, children.iter()));
        }

        return Some(*next);
      }
    })
  }

  /// Returns whether `holder` holds `id`, or holds something that carries it.
  pub fn is_carrying(&self, holder: ObjectId, id: ObjectId) -> bool {
    holder != id && self.is_holding(holder, id)
  }

  /// Returns who carries `id`: the holder of the outermost object it is in, or `None` when unheld or unknown.
  pub fn find_carrier(&self, id: ObjectId) -> Option<ObjectId> {
    std::iter::successors(self.get_parent(id), |holder| self.get_parent(*holder)).last()
  }

  /// Returns the stamp of the holder relation ([`IdMap::get_stamp`]), which advances whenever a holder's contents
  /// change.
  pub fn get_children_stamp(&self) -> u64 {
    self.children.get_stamp()
  }

  /// Puts `id` last under `parent`, or under nothing, without switching it online or offline.
  ///
  /// Returns `false`, changing nothing, when either is unknown or `id` is or holds `parent`. A change in play goes
  /// through [`Self::transfer`].
  pub(crate) fn set_parent(&mut self, id: ObjectId, parent: Option<ObjectId>) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    if let Some(parent) = parent
      && (!self.records.contains(parent) || self.is_holding(id, parent))
    {
      return false;
    }

    let from: Option<ObjectId> = self.find_carrier(id);
    let to: Option<ObjectId> = parent.map(|parent| self.find_carrier(parent).unwrap_or(parent));
    let previous: Option<ObjectId> = self.parents.remove(id);

    if previous != parent {
      self.tell_transfer(id, from, to);
    }

    if let Some(previous) = previous
      && let Some(children) = self.children.get_mut(previous)
    {
      children.retain(|child| *child != id);

      if children.is_empty() {
        self.children.remove(previous);
      }
    }

    if let Some(parent) = parent {
      self.parents.insert(id, parent);

      match self.children.get_mut(parent) {
        Some(children) => children.push(id),
        None => {
          self.children.insert(parent, vec![id]);
        }
      }
    }

    true
  }

  /// Transfers `id` to `holder` at `tick`, as A-Life's ownership events do (`GE_OWNERSHIP_TAKE`,
  /// `GE_OWNERSHIP_REJECT`).
  ///
  /// The object goes last under the holder and switches online or offline with it, along with everything it holds.
  /// Without a holder it keeps its switching and its own recorded place, which the holder's moves never updated, so a
  /// drop must place it.
  ///
  /// Returns `false`, changing nothing, when either is unknown or `id` is or holds `holder`.
  pub fn transfer(&mut self, id: ObjectId, holder: Option<ObjectId>, tick: u64) -> bool {
    if !self.set_parent(id, holder) {
      return false;
    }

    match holder {
      Some(holder) if self.is_online(holder) => {
        self.bring_online(id, tick);
      }
      Some(_) => {
        self.take_offline(id);
      }
      None => {}
    }

    true
  }

  /// Brings `id` online at `tick` with what it holds and, for a squad, its members (`add_online`, `switch_online`).
  ///
  /// Objects already online keep their tick. Returns the objects that came online.
  pub fn bring_online(&mut self, id: ObjectId, tick: u64) -> Vec<ObjectId> {
    let mut pending: Vec<ObjectId> = vec![id];
    let mut switched: Vec<ObjectId> = Vec::new();

    while let Some(id) = pending.pop() {
      if self.records.contains(id) && !self.online.contains(id) {
        self.online.insert(id, ObjectOnline { since: tick });
        self.lifecycle.add_online(id);
        switched.push(id);
      }

      pending.extend(self.get_followers(id));
    }

    switched
  }

  /// Takes `id` offline with what it holds and, for a squad, its members. Returns the objects that went offline.
  pub fn take_offline(&mut self, id: ObjectId) -> Vec<ObjectId> {
    let mut pending: Vec<ObjectId> = vec![id];
    let mut switched: Vec<ObjectId> = Vec::new();

    while let Some(id) = pending.pop() {
      if self.online.remove(id).is_some() {
        self.lifecycle.add_offline(id);
        switched.push(id);
      }

      pending.extend(self.get_followers(id));
    }

    switched
  }

  /// Takes every object offline except `kept` and what it holds, regardless of switching.
  ///
  /// X-Ray's level change loads all objects anew, each offline (`m_bOnline`), and spawns the actor with its items.
  pub fn take_offline_except(&mut self, kept: ObjectId) {
    let left: Vec<ObjectId> = self
      .online
      .iter()
      .map(|(id, _)| id)
      .filter(|id| !self.is_holding(kept, *id))
      .collect();

    for id in left {
      self.online.remove(id);
      self.lifecycle.add_offline(id);
    }
  }

  /// Returns the squads table.
  pub fn get_groups(&self) -> &IdMap<ObjectGroup> {
    &self.groups
  }

  /// Returns the members table, naming each member's squad.
  pub fn get_members(&self) -> &IdMap<ObjectMember> {
    &self.members
  }

  /// Returns the members of squad `id`, commander first; empty when not a squad.
  pub fn get_group_members(&self, id: ObjectId) -> &[ObjectId] {
    self.groups.get(id).map_or(&[], |group| group.members.as_slice())
  }

  /// Makes `id` a squad assigned to `smart`, keeping existing members; `false` when unknown.
  pub fn form_group(&mut self, id: ObjectId, smart: Option<ObjectId>) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    match self.groups.get_mut(id) {
      Some(group) => group.smart = smart,
      None => {
        self.groups.insert(
          id,
          ObjectGroup {
            members: Vec::new(),
            smart,
          },
        );
      }
    }

    true
  }

  /// Adds `member` last to squad `group` (`register_member`), leaving any previous squad; creates the squad row when
  /// missing.
  ///
  /// Returns `false`, changing nothing, when either is unknown or they are the same.
  pub fn join_group(&mut self, group: ObjectId, member: ObjectId) -> bool {
    if group == member || !self.records.contains(group) || !self.records.contains(member) {
      return false;
    }

    self.leave_group(member);

    match self.groups.get_mut(group) {
      Some(row) => row.members.push(member),
      None => {
        self.groups.insert(
          group,
          ObjectGroup {
            members: vec![member],
            smart: None,
          },
        );
      }
    }

    self.members.insert(member, ObjectMember { group });

    true
  }

  /// Removes `member` from its squad, if any.
  fn leave_group(&mut self, member: ObjectId) {
    if let Some(row) = self.members.remove(member)
      && let Some(group) = self.groups.get_mut(row.group)
    {
      group.members.retain(|id| *id != member);
    }
  }

  /// Returns whether `holder` is `id` or holds it at any depth.
  fn is_holding(&self, holder: ObjectId, id: ObjectId) -> bool {
    let mut current: Option<ObjectId> = Some(id);

    while let Some(id) = current {
      if id == holder {
        return true;
      }

      current = self.parents.get(id).copied();
    }

    false
  }

  /// Returns the objects that switch with `id`: held objects and a squad's members.
  fn get_followers(&self, id: ObjectId) -> impl Iterator<Item = ObjectId> + '_ {
    self.get_children(id).iter().chain(self.get_group_members(id)).copied()
  }

  /// Returns the squad whose first member is `id`, which stands where `id` does (`register_member`).
  fn find_led_group(&self, id: ObjectId) -> Option<ObjectId> {
    let group: ObjectId = self.members.get(id)?.group;

    (self.get_group_members(group).first() == Some(&id)).then_some(group)
  }

  /// Writes `place` to squad `group`, keeping its own level. A squad on no level gets no vertex.
  fn write_group_place(&mut self, group: ObjectId, place: ObjectPlace) {
    let level: Option<LevelId> = self.get_level(group);

    self.write_place(
      group,
      ObjectPlace {
        level,
        game_vertex: level.and(place.game_vertex),
        ..place
      },
    );
  }

  /// Counts a teleport of `id`, and a cut when `kind` is one.
  fn count_teleport(&mut self, id: ObjectId, kind: TeleportKind) {
    Self::count_in(&mut self.teleports, id);

    if kind == TeleportKind::Cut {
      Self::count_in(&mut self.cuts, id);
    }
  }

  /// Adds one to `id`'s count in `counts`.
  fn count_in(counts: &mut IdMap<u64>, id: ObjectId) {
    match counts.get_mut(id) {
      Some(count) => *count += 1,
      None => {
        counts.insert(id, 1);
      }
    }
  }

  /// Writes `place` into the record and level of `id`, reindexing only on a level change; `false` when unknown.
  ///
  /// The same place writes nothing, so a creature moved in place every tick leaves the stamp of the records unchanged.
  fn write_place(&mut self, id: ObjectId, place: ObjectPlace) -> bool {
    match self.get_place(id) {
      None => return false,
      Some(standing) if standing.is_same(&place) => return true,
      Some(_) => {}
    }

    let Some(record) = self.records.get_mut(id) else {
      return false;
    };

    record.position = place.position;
    record.direction = place.direction;
    record.game_vertex = place.game_vertex;

    if self.get_level(id) != place.level {
      self.place_on(id, place.level);
    }

    true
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

  /// Tells the lifecycle that `id`, and with it all it carries, went from the carrier `from` to `to`.
  fn tell_transfer(&mut self, id: ObjectId, from: Option<ObjectId>, to: Option<ObjectId>) {
    let moved: Vec<ObjectId> = std::iter::once(id).chain(self.iter_carried(id)).collect();

    for object in moved {
      if let Some(record) = self.records.get(object) {
        self.lifecycle.add_transfer(ObjectTransfer {
          object,
          entity: record.entity.clone(),
          from,
          to,
        });
      }
    }
  }

  /// Puts `id` on `level`, or on none, updating the level index.
  fn place_on(&mut self, id: ObjectId, level: Option<LevelId>) {
    if let Some(previous) = self.levels.remove(id)
      && let Some(objects) = self.on_level.get_mut(&previous)
    {
      objects.remove(&id);

      if objects.is_empty() {
        self.on_level.remove(&previous);
      }
    }

    if let Some(level) = level {
      self.levels.insert(id, level);
      self.on_level.entry(level).or_default().insert(id);
    }
  }
}
