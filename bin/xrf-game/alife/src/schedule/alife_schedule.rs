use xrf_game_objects::{IdMap, ObjectId, ObjectRegistry, ObjectSchedule, StateDigest, StateHasher};

use crate::schedule::alife_schedule_report::AlifeScheduleReport;

/// Offline update order, following X-Ray's schedule registry (`CALifeScheduleRegistry`). Each update walks objects
/// needing updates ([`ObjectRegistry::needs_update`]) in id order across levels, takes up to `objects_per_update`,
/// never one twice, and resumes after the last taken. Unlike X-Ray, which keeps a separate list on another thread, it
/// reads the registry during the walk on the loop thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlifeSchedule {
  /// Id the next walk starts at.
  next: ObjectId,
}

impl Default for AlifeSchedule {
  /// New game schedule, starting at the first id.
  fn default() -> Self {
    Self {
      next: ObjectId::of_index(0),
    }
  }
}

impl StateDigest for AlifeSchedule {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { next } = self;

    next.digest(hasher);
  }
}

impl AlifeSchedule {
  /// Returns the id the next walk starts at.
  pub fn get_next(&self) -> ObjectId {
    self.next
  }

  /// Runs one update at `tick`, updating up to `count` due offline objects.
  pub fn update(&mut self, objects: &mut ObjectRegistry, count: usize, tick: u64) -> AlifeScheduleReport {
    let due: Vec<ObjectId> = self.take_due(objects, count);
    let schedules: &mut IdMap<ObjectSchedule> = objects.get_schedules_mut();

    // What an object does offline (its graph movement, a squad's or a smart terrain's choices) runs before its stamp, so
    // it reads how long it has waited; nothing does yet.
    for id in &due {
      if let Some(schedule) = schedules.get_mut(*id) {
        schedule.updated = Some(tick);
      }
    }

    AlifeScheduleReport {
      tick: Some(tick),
      updated: due.len(),
    }
  }

  /// Takes up to `count` due objects in id order from the last stop, wrapping at most once, in the order taken.
  pub fn take_due(&mut self, objects: &ObjectRegistry, count: usize) -> Vec<ObjectId> {
    let schedules: &IdMap<ObjectSchedule> = objects.get_schedules();
    let next: ObjectId = self.next;
    let due: Vec<ObjectId> = schedules
      .iter_from(next)
      .chain(schedules.iter().take_while(|(id, _)| *id < next))
      .map(|(id, _)| id)
      .filter(|id| objects.needs_update(*id))
      .take(count)
      .collect();

    // Past the last slot the walk starts again at the first, as it wraps round anyway.
    if let Some(last) = due.last() {
      self.next = ObjectId::of_index(last.get_index().wrapping_add(1));
    }

    due
  }
}
