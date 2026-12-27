use xrf_game_objects::{IdMap, ObjectId, ObjectRegistry, ObjectSchedule};
use xrf_game_serialization::StateSerialize;

use crate::schedule::alife_schedule_report::AlifeScheduleReport;

/// Order in which offline objects update, after X-Ray's `CALifeScheduleRegistry`.
///
/// Each update walks the objects that need one ([`ObjectRegistry::needs_update`]) in id order over all levels. It takes
/// up to `objects_per_update`, never one twice, and continues after the last one taken. X-Ray keeps a separate list on
/// another thread; here the walk reads the registry on the loop thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct AlifeSchedule {
  /// Id at which the next walk starts.
  #[state(required)]
  next: ObjectId,
}

impl Default for AlifeSchedule {
  /// Creates the schedule of a new game, which starts at the first id.
  fn default() -> Self {
    Self {
      next: ObjectId::of_index(0),
    }
  }
}

impl AlifeSchedule {
  /// Returns the id at which the next walk starts.
  pub fn get_next(&self) -> ObjectId {
    self.next
  }

  /// Updates up to `count` offline objects that need it at `tick`.
  pub fn update(&mut self, objects: &mut ObjectRegistry, count: usize, tick: u64) -> AlifeScheduleReport {
    let due: Vec<ObjectId> = self.take_due(objects, count);
    let schedules: &mut IdMap<ObjectSchedule> = objects.get_schedules_mut();

    // Nothing happens to an object here yet. Its offline work must run before its tick is set, so it can read how long
    // it waited.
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

  /// Takes up to `count` objects that need an update, in id order from the last stop, wrapping at most once.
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

    // An id past the last slot is fine, as the walk then starts at the first.
    if let Some(last) = due.last() {
      self.next = ObjectId::of_index(last.get_index().wrapping_add(1));
    }

    due
  }
}
