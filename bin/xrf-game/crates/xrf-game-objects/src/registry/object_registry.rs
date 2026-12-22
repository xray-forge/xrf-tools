use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_archive::Archived;
use xrf_spawn::{AlifeClass, AlifeObjectInherited, ClsId, SpawnPlacedObject, SpawnPlacedObjects};

use crate::id::id_map::IdMap;
use crate::id::object_id::ObjectId;
use crate::id::object_ids::ObjectIds;
use crate::id::object_table::ObjectTable;
use crate::record::object_ammo::ObjectAmmo;
use crate::record::object_box::ObjectBox;
use crate::record::object_character::ObjectCharacter;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_group::ObjectGroup;
use crate::record::object_item::ObjectItem;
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
use crate::registry::object_lifecycle::ObjectLifecycle;
use crate::registry::object_release::ObjectRelease;
use crate::teleport::object_teleports::ObjectTeleports;
use crate::teleport::teleport_cause::TeleportCause;
use crate::teleport::teleport_kind::TeleportKind;

/// Game objects as id-keyed tables, X-Ray's object registry and the one store systems share. It is data, not a system:
/// the game state owns it and lends parts to systems as context. Beside every object's record it holds concern tables,
/// used characters, online and teleport tables, and level and holder relations with their indexes; systems needing more
/// add a table, not a record field. Its methods log what they create, release and switch (`take_lifecycle`). Rows and
/// relations change only through its methods, which keep tables, indexes and counts consistent; places change only by
/// `move_to` or `teleport_to`, names by `set_name`, and schedule values in place (`get_schedules_mut`).
///
/// Its digest takes every table in id order, indexes included, so indexes out of sync with their tables show; a save
/// keeps the tables and a load rebuilds the indexes from them.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
#[archived(rebuild = "rebuild")]
pub struct ObjectRegistry {
  /// What every object is: a save without records holds no game.
  #[archived(required)]
  records: IdMap<ObjectRecord>,
  creatures: IdMap<ObjectCreature>,
  ammo: IdMap<ObjectAmmo>,
  items: IdMap<ObjectItem>,
  weapons: IdMap<ObjectWeapon>,
  boxes: IdMap<ObjectBox>,
  schedules: IdMap<ObjectSchedule>,
  groups: IdMap<ObjectGroup>,
  members: IdMap<ObjectMember>,
  traders: IdMap<ObjectTrader>,
  visuals: IdMap<ObjectVisual>,
  /// Specific characters handed out by picks, in id order (A-Life's `CSpecificCharacterRegistry`); class picks skip
  /// them. A character stays when its trader is released and leaves only when the trader gets another.
  used_characters: BTreeSet<String>,
  /// Online objects, at most a few thousand, so per-frame walks visit only them.
  online: ObjectTable<ObjectOnline>,
  /// Teleport count per object since creation or insertion (`teleport_to`), with rows only for teleported objects;
  /// moves never touch it. Dense, as every online object's count is read each tick.
  teleports: IdMap<u64>,
  /// How many of each object's teleports were cuts, with rows only for objects cut; a save written before cuts were
  /// counted reads as none.
  cuts: IdMap<u64>,
  /// Graph level of each object on one.
  levels: IdMap<u8>,
  /// Holder of each held object, as a stalker holds an item.
  parents: IdMap<ObjectId>,
  /// Held objects of each holder in insertion order, the index of `parents`. State to keep whole rather than
  /// an index to rebuild: rebuilt from `parents`, which walks in id order, a re-parented item would move and the
  /// digest with it.
  children: IdMap<Vec<ObjectId>>,
  /// Objects on each level in id order, the index of `levels`.
  #[archived(derived = "the index of `levels`, rebuilt from it after a load")]
  on_level: BTreeMap<u8, BTreeSet<ObjectId>>,
  ids: ObjectIds,
  /// What its methods did to objects since the game state last took it to hand on to the systems.
  #[archived(
    transient = "taken and handed on within the step or command that wrote it, telling nothing the tables do not"
  )]
  lifecycle: ObjectLifecycle,
}

impl ObjectRegistry {
  /// Rebuilds what a save leaves out from the tables read: the level index from `levels`, and every record's slot
  /// reserved in `ids` as an insert reserves it, so an allocator a save lacks or holds stale never hands out the slot
  /// of an object that stands. A save written whole changes nothing here.
  fn rebuild(&mut self) {
    let mut on_level: BTreeMap<u8, BTreeSet<ObjectId>> = BTreeMap::new();

    for (id, level) in self.levels.iter() {
      on_level.entry(*level).or_default().insert(id);
    }

    self.on_level = on_level;

    for (id, _) in self.records.iter() {
      self.ids.reserve(id);
    }
  }
}

impl ObjectRegistry {
  /// Minimum health for offline updates (`EPS_L` in `CSE_ALifeMonsterAbstract::need_update`); going offline needs only
  /// above zero.
  const UPDATED_HEALTH: f32 = 0.0001;

  /// Creates a new game's objects from the spawn, all offline, with ids in spawn order as X-Ray assigns them
  /// (`xrServer::PerformIDgen`), not the packets' own. Parents are found by spawn id; level ids are the game graph's
  /// (`xrf-game-graph`).
  pub fn of_spawn(placed: &SpawnPlacedObjects) -> Self {
    let numbered: Vec<(ObjectId, &SpawnPlacedObject)> =
      (0..=u32::MAX).map(ObjectId::of_index).zip(&placed.objects).collect();
    let ids: BTreeMap<u16, ObjectId> = numbered
      .iter()
      .map(|(id, object)| (object.object.header.spawn_id, *id))
      .collect();
    let mut registry: Self = Self::default();

    for (id, object) in &numbered {
      registry.insert(*id, ObjectRecord::of_spawn(&object.object), object.level);
      registry.fill_concerns(*id, object);
    }

    // Held after all are put, as a holder may come after what it holds.
    for (id, object) in &numbered {
      let parent_id: u16 = object.object.header.parent_id;

      if parent_id != u16::MAX
        && let Some(parent) = ids.get(&parent_id)
      {
        registry.set_parent(*id, Some(*parent));
      }
    }

    registry
  }

  /// Returns the schedule table: stalkers, monsters, smart terrains and squads A-Life may update offline.
  pub fn get_schedules(&self) -> &IdMap<ObjectSchedule> {
    &self.schedules
  }

  /// Returns the schedule table for changing row values.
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

  /// Returns whether A-Life updates `id` offline now: it has a schedule row, is offline and in no squad, and by kind is
  /// directly controlled and alive (creatures), directly controlled (smart zones), or always (squads). Read from the
  /// tables each time rather than kept as a list, so it cannot drift as X-Ray's schedule registry does.
  pub fn needs_update(&self, id: ObjectId) -> bool {
    let Some(schedule) = self.schedules.get(id) else {
      return false;
    };

    if self.is_online(id) || self.members.contains(id) {
      return false;
    }

    match schedule.kind {
      ObjectScheduleKind::Group => true,
      ObjectScheduleKind::SmartZone => schedule.direct_control,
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

  /// Returns whether `id` is a living creature ([`ObjectCreature::is_alive`]); `false` for an object with no creature
  /// row, which is neither alive nor dead.
  pub fn is_alive(&self, id: ObjectId) -> bool {
    self.creatures.get(id).is_some_and(ObjectCreature::is_alive)
  }

  /// Sets `id`'s creature row; `false` when it does not exist.
  pub fn set_creature(&mut self, id: ObjectId, creature: ObjectCreature) -> bool {
    if !self.records.contains(id) {
      return false;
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

  /// Returns the inventory items table: every item's condition.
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

  /// Returns the inventory boxes table: whether each opens and takes items in.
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

  /// Returns the weapons table: each weapon's magazine and addons.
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

  /// Returns the traders table: stalkers, traders and the actor.
  pub fn get_traders(&self) -> &IdMap<ObjectTrader> {
    &self.traders
  }

  /// Sets `id`'s trader row from its spawn or section; `false` when it does not exist. Its character is not marked
  /// used, since X-Ray counts only picks.
  pub fn set_trader(&mut self, id: ObjectId, trader: ObjectTrader) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    self.traders.insert(id, trader);

    true
  }

  /// Assigns `character` to trader `id` with its rank and reputation, marking it used and the previous one unused
  /// (`set_specific_character`); `false` without a trader row.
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

  /// Returns the visuals table: the model every object wearing one stands in (`CSE_Visual`), a creature's the one its
  /// body is read from, a prop's the one its shell is.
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

  /// Returns whether `id` may go offline beyond its switching: not a dead creature or empty ammo box
  /// (`can_switch_offline` of `CSE_ALifeCreatureAbstract` and `CSE_ALifeItemAmmo`).
  pub fn may_go_offline(&self, id: ObjectId) -> bool {
    self.creatures.get(id).is_none_or(ObjectCreature::is_alive) && self.ammo.get(id).is_none_or(|ammo| ammo.rounds != 0)
  }

  /// Inserts `record` at `id` on `level`, offline and unheld, as new games and saves do; later creations take other
  /// ids. `false` when the slot is taken.
  pub fn insert(&mut self, id: ObjectId, record: ObjectRecord, level: Option<u8>) -> bool {
    if self.records.find_in_slot(id.get_index()).is_some() {
      return false;
    }

    self.ids.reserve(id);
    self.records.insert(id, record);
    self.place_on(id, level);

    true
  }

  /// Creates an object of `section` and its `class` at `place` while the game plays, as `alife():create` creates one:
  /// of no spawn entry and no story, named by its section and slot and switched by its class, offline and unheld.
  /// `None` once all slots are used or retired. What its kind holds besides, its concern rows, is its caller's to set.
  pub fn create_in_play(&mut self, section: &str, class: &ClsId, place: ObjectPlace) -> Option<ObjectId> {
    let id: ObjectId = self.create(
      ObjectRecord {
        section: String::from(section),
        name: String::new(),
        class: class.clone(),
        position: place.position,
        direction: place.direction,
        game_vertex: place.game_vertex,
        level_vertex: place.level_vertex,
        story_id: None,
        spawn_id: ObjectRecord::NO_SPAWN_ID,
        switching: ObjectSwitching::of_class(AlifeClass::from_cls_id(class), ObjectSwitching::CREATED_FLAGS),
      },
      place.level,
    )?;

    // Its name holds its slot, known once it has one.
    self.set_name(id, ObjectRecord::name_created(section, id));

    Some(id)
  }

  /// Creates `record` as it stands on `level`, offline and unheld, under the next id (`ObjectIds`); `None` once all
  /// slots are used or retired. It starts with zero teleports, so its first teleport counts one.
  pub fn create(&mut self, record: ObjectRecord, level: Option<u8>) -> Option<ObjectId> {
    let id: ObjectId = self.ids.take()?;

    self.records.insert(id, record);
    self.place_on(id, level);
    self.lifecycle.add_created(id);

    Some(id)
  }

  /// Releases `id` and everything it holds, as `CALifeSimulatorBase::release` does: each leaves its holder and squad, a
  /// released squad's members leave it, and all their rows go. Slots are reused a generation later. Returns what was
  /// released, also told to the lifecycle; empty for an unknown object.
  pub fn release(&mut self, id: ObjectId) -> ObjectRelease {
    if !self.records.contains(id) {
      return ObjectRelease::default();
    }

    self.set_parent(id, None);

    let mut pending: Vec<ObjectId> = vec![id];
    let mut released: Vec<ObjectId> = Vec::new();

    while let Some(id) = pending.pop() {
      if let Some(children) = self.children.remove(id) {
        pending.extend(children);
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

  /// Renames `id`; `false` when it does not exist. Names are unindexed; objects created in play start with
  /// `ObjectRecord::name_created`.
  pub fn set_name(&mut self, id: ObjectId, name: String) -> bool {
    let Some(record) = self.records.get_mut(id) else {
      return false;
    };

    record.name = name;

    true
  }

  /// Returns `id`'s graph level; `None` when off the graph or unknown.
  pub fn get_level(&self, id: ObjectId) -> Option<u8> {
    self.levels.get(id).copied()
  }

  /// Lists objects on `level` in id order.
  pub fn get_level_objects(&self, level: u8) -> impl Iterator<Item = ObjectId> + '_ {
    self.on_level.get(&level).into_iter().flatten().copied()
  }

  /// Returns the object count on `level`.
  pub fn count_on_level(&self, level: u8) -> usize {
    self.on_level.get(&level).map_or(0, BTreeSet::len)
  }

  /// Returns `id`'s place, for partial updates (`ObjectPlace { position, ..place }`); `None` when unknown.
  pub fn get_place(&self, id: ObjectId) -> Option<ObjectPlace> {
    let record: &ObjectRecord = self.records.get(id)?;

    Some(ObjectPlace {
      position: record.position,
      direction: record.direction,
      level: self.get_level(id),
      game_vertex: record.game_vertex,
      level_vertex: record.level_vertex,
    })
  }

  /// Moves `id` to `place` continuously from its last position, so presentation may interpolate; not counted. A squad
  /// `id` is the first member of moves with it, on its own level. `false` when unknown.
  pub fn move_to(&mut self, id: ObjectId, place: ObjectPlace) -> bool {
    if !self.write_place(id, place) {
      return false;
    }

    if let Some(group) = self.find_led_group(id) {
      self.write_group_place(group, place);
    }

    true
  }

  /// Teleports `id` to `place` without a path for `cause`, and counts it with the kind `cause` gives across the
  /// distance from where it stood, so presentation sees differing counts and snaps, or starts over on a cut. A squad
  /// `id` is the first member of is teleported with it, on its own level, and counted with the same kind. `false`,
  /// counting nothing, when unknown.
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

  /// Returns `id`'s teleports since creation or insertion; none when never teleported or unknown.
  pub fn get_teleports(&self, id: ObjectId) -> ObjectTeleports {
    ObjectTeleports {
      count: self.teleports.get(id).copied().unwrap_or(0),
      cuts: self.cuts.get(id).copied().unwrap_or(0),
    }
  }

  /// Returns what its methods did to objects since the lifecycle was last taken.
  pub fn get_lifecycle(&self) -> &ObjectLifecycle {
    &self.lifecycle
  }

  /// Takes what its methods did to objects since the last take, for the game state to hand on to its systems.
  pub fn take_lifecycle(&mut self) -> ObjectLifecycle {
    std::mem::take(&mut self.lifecycle)
  }

  /// Returns the online table.
  pub fn get_online(&self) -> &ObjectTable<ObjectOnline> {
    &self.online
  }

  pub fn is_online(&self, id: ObjectId) -> bool {
    self.online.contains(id)
  }

  /// Returns `id`'s holder; `None` when unheld or unknown.
  pub fn get_parent(&self, id: ObjectId) -> Option<ObjectId> {
    self.parents.get(id).copied()
  }

  /// Returns the objects `id` holds, in insertion order.
  pub fn get_children(&self, id: ObjectId) -> &[ObjectId] {
    self.children.get(id).map_or(&[], Vec::as_slice)
  }

  /// Returns the stamp of what each holder holds (`IdMap::get_stamp`), which every change of a holder moves.
  pub fn get_children_stamp(&self) -> u64 {
    self.children.get_stamp()
  }

  /// Puts `id` last under `parent`, or under nothing, leaving who is online as it is, as a spawn's parents are read;
  /// `false`, changing nothing, when either is unknown or `id` is or holds `parent`. Private to the registry, so a
  /// change in play can only go through `transfer`.
  pub(crate) fn set_parent(&mut self, id: ObjectId, parent: Option<ObjectId>) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    if let Some(parent) = parent
      && (!self.records.contains(parent) || self.is_holding(id, parent))
    {
      return false;
    }

    if let Some(previous) = self.parents.remove(id)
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

  /// Hands `id` to `holder` at `tick`, as A-Life's ownership events (`GE_OWNERSHIP_TAKE`, `GE_OWNERSHIP_REJECT`) do:
  /// it goes last under the holder and switches online or offline with it, with what it holds, as A-Life switches
  /// an object's children with it. Let go, under nothing, it stays online or offline as it was, and where its own
  /// record stands, which a holder's moves never carried, so a drop places it. `false`, changing nothing, where
  /// `set_parent` refuses. Whether it ended online is `is_online`'s.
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

  /// Brings `id` online at `tick` with what it holds and, for squads, their members, as `add_online` and the group's
  /// `switch_online` do. Already-online objects keep their tick. Returns the objects that came online.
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

  /// Takes `id` offline with what it holds and, for squads, their members, returning the objects that went offline.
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

  /// Takes every object offline but `kept` and what it holds, whatever keeps it online, as a level change loads all
  /// objects anew, each offline (`CSE_ALifeObject`'s `m_bOnline`), and spawns the actor with what it carries.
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

  /// Returns the squad table.
  pub fn get_groups(&self) -> &IdMap<ObjectGroup> {
    &self.groups
  }

  /// Returns the members table, naming each member's squad.
  pub fn get_members(&self) -> &IdMap<ObjectMember> {
    &self.members
  }

  /// Returns squad `id`'s members, commander first; empty when not a squad.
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

  /// Makes `member` the last member of squad `group` (`register_member`), leaving any previous squad; creates an
  /// unassigned squad row if needed. `false`, changing nothing, when either is unknown or they are the same.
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

  /// Returns the objects that switch with `id`: what it holds and a squad's members.
  fn get_followers(&self, id: ObjectId) -> impl Iterator<Item = ObjectId> + '_ {
    self.get_children(id).iter().chain(self.get_group_members(id)).copied()
  }

  /// Returns the squad whose first member `id` is, which stands where `id` does (`register_member`); `None` otherwise.
  fn find_led_group(&self, id: ObjectId) -> Option<ObjectId> {
    let group: ObjectId = self.members.get(id)?.group;

    (self.get_group_members(group).first() == Some(&id)).then_some(group)
  }

  /// Writes `place` to squad `group`, keeping the squad's own level.
  fn write_group_place(&mut self, group: ObjectId, place: ObjectPlace) {
    let level: Option<u8> = self.get_level(group);

    self.write_place(group, ObjectPlace { level, ..place });
  }

  /// Adds one to `id`'s teleport count, and to its cuts for a `kind` that is one.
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

  /// Writes `place` into `id`'s record and level, reindexing only on a level change, so same-level moves cost one
  /// write. A place where it stands writes nothing, so a creature standing still, moved there every tick, leaves the
  /// records' stamp as it was. `false` when unknown.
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
    record.level_vertex = place.level_vertex;

    if self.get_level(id) != place.level {
      self.place_on(id, place.level);
    }

    true
  }

  /// Removes every row of released `id`. Every table is named, so a new table does not build until its release is
  /// handled.
  fn forget(&mut self, id: ObjectId) {
    let Self {
      records,
      creatures,
      ammo,
      items,
      weapons,
      boxes,
      schedules,
      groups,
      members,
      traders,
      visuals,
      // A character stays given out past its trader's release, as X-Ray's registry keeps it.
      used_characters: _,
      online,
      teleports,
      cuts,
      // Taken by `place_on` and by the release's walk over what each object holds, which keep their indexes in step.
      levels: _,
      on_level: _,
      children: _,
      parents,
      ids,
      // Told of the release by `release` itself, for the tables kept outside.
      lifecycle: _,
    } = self;

    if let Some(group) = groups.remove(id) {
      for member in group.members {
        members.remove(member);
      }
    }

    parents.remove(id);
    records.remove(id);
    creatures.remove(id);
    ammo.remove(id);
    items.remove(id);
    weapons.remove(id);
    boxes.remove(id);
    traders.remove(id);
    visuals.remove(id);
    schedules.remove(id);
    online.remove(id);
    teleports.remove(id);
    cuts.remove(id);
    ids.release(id);
  }

  /// Puts `id` on `level`, or none, updating the level index.
  fn place_on(&mut self, id: ObjectId, level: Option<u8>) {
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

  /// Fills spawned object `id`'s concern tables from its packet.
  fn fill_concerns(&mut self, id: ObjectId, placed: &SpawnPlacedObject) {
    let inherited: &AlifeObjectInherited = &placed.object.inherited;

    if let Some(creature) = inherited.get_creature() {
      self.creatures.insert(
        id,
        ObjectCreature {
          health: creature.health,
        },
      );
    }

    if let Some(visual) = inherited.get_visual().and_then(ObjectVisual::of_name) {
      self.visuals.insert(id, visual);
    }

    if let AlifeObjectInherited::CseAlifeItemAmmo(ammo) = inherited {
      self.ammo.insert(
        id,
        ObjectAmmo {
          rounds: ammo.update_ammo_left,
        },
      );
    }

    if let Some(item) = inherited.get_item() {
      // A weapon's update packet carries the condition the engine reads over the spawn packet's.
      let condition: f32 = inherited
        .get_weapon()
        .map_or(item.condition, |weapon| weapon.get_update_condition());

      self.items.insert(id, ObjectItem { condition });
    }

    if let Some(weapon) = inherited.get_weapon() {
      self.weapons.insert(
        id,
        ObjectWeapon {
          rounds: weapon.update_ammo_elapsed,
          ammo_type: weapon.update_ammo_type,
          addon_flags: weapon.update_addon_flags,
        },
      );
    }

    if let AlifeObjectInherited::CseAlifeInventoryBox(inventory_box) = inherited {
      self.boxes.insert(
        id,
        ObjectBox {
          can_take: inventory_box.can_take != 0,
          is_closed: inventory_box.is_closed != 0,
        },
      );
    }

    if let Some(trader) = inherited.get_trader() {
      self.traders.insert(
        id,
        ObjectTrader {
          profile: trader.character_profile.clone(),
          character: Some(trader.specific_character.clone()).filter(|character| !character.is_empty()),
          rank: ObjectTrader::read_value(trader.rank.cast_signed()),
          reputation: ObjectTrader::read_value(trader.reputation.cast_signed()),
          is_infinite_ammo: trader.trader_flags & ObjectTrader::INFINITE_AMMO_FLAG != 0,
        },
      );
    }

    if let Some(kind) = ObjectScheduleKind::of_class(inherited.get_class()) {
      let direct_control: bool = inherited
        .get_abstract()
        .is_some_and(|abstract_object| abstract_object.direct_control != 0);

      self.schedules.insert(
        id,
        ObjectSchedule {
          kind,
          direct_control,
          updated: None,
        },
      );
    }
  }
}
