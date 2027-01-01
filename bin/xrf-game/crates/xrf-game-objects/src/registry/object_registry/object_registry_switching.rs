use crate::id::object_id::ObjectId;
use crate::id::object_table::ObjectTable;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_online::ObjectOnline;
use crate::record::object_schedule_kind::ObjectScheduleKind;
use crate::registry::object_registry::ObjectRegistry;

impl ObjectRegistry {
  /// Minimum health for offline updates (`EPS_L` in `CSE_ALifeMonsterAbstract::need_update`); going offline only needs
  /// health above zero.
  const UPDATED_HEALTH: f32 = 0.0001;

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

  /// Returns whether the state of `id` lets it go offline: a dead creature and an empty ammo box stay online
  /// (`can_switch_offline` of `CSE_ALifeCreatureAbstract` and `CSE_ALifeItemAmmo`).
  pub fn may_go_offline(&self, id: ObjectId) -> bool {
    self.creatures.get(id).is_none_or(ObjectCreature::is_alive) && self.ammo.get(id).is_none_or(|ammo| ammo.rounds != 0)
  }

  /// Returns the online table.
  pub fn get_online(&self) -> &ObjectTable<ObjectOnline> {
    &self.online
  }

  pub fn is_online(&self, id: ObjectId) -> bool {
    self.online.contains(id)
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

  /// Returns the objects that switch with `id`: held objects and a squad's members.
  fn get_followers(&self, id: ObjectId) -> impl Iterator<Item = ObjectId> + '_ {
    self.get_children(id).iter().chain(self.get_group_members(id)).copied()
  }
}
