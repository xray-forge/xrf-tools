use std::time::Duration;

use xrf_game_archive::StateHasher;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectRegistry, ObjectSwitching};
use xrf_math::glam::Vec3;

use crate::alife::Alife;
use crate::alife_context::AlifeContext;
use crate::alife_state::AlifeState;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::AlifeHooks;
use crate::schedule::alife_schedule::AlifeSchedule;
use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::settings::alife_settings::AlifeSettings;
use crate::switch::alife_switch_report::AlifeSwitchReport;
use crate::tests::fixtures::{LEVEL, object, registry, schedule};

/// Steps a new game's A-Life once at `tick` by Call of Pripyat's settings over `objects`, with the actor at the test
/// level's origin.
fn stepped(objects: &mut ObjectRegistry, tick: u64) -> AlifeState {
  let settings: AlifeSettings = AlifeSettings::default();
  let mut state: AlifeState = AlifeState::default();
  let hooks: AlifeHooks = AlifeHooks::default();
  let mut events: Vec<AlifeEvent> = Vec::new();

  Alife::step(
    &LoopTime {
      tick,
      ..LoopTime::new(Duration::from_millis(10))
    },
    AlifeContext {
      settings: &settings,
      state: &mut state,
      objects,
      hooks: &hooks,
      level: Some(LEVEL),
      actor: Vec3::ZERO,
      events: &mut events,
    },
  )
  .expect("A-Life steps");

  state
}

#[test]
fn moves_with_the_time_to_its_next_update() {
  let updated: AlifeState = stepped(&mut ObjectRegistry::default(), 0);

  assert_ne!(updated.until_update, AlifeState::default().until_update);
  assert_ne!(
    StateHasher::hash_of(&updated),
    StateHasher::hash_of(&AlifeState::default())
  );
}

/// Two updates at one tick, one taking an object and one not, differ only in schedule position; reports are not
/// digested.
#[test]
fn moves_with_where_the_schedules_walk_stands() {
  let mut scheduled: ObjectRegistry = registry(vec![object(1_000.0, ObjectSwitching::ByDistance)]);

  schedule(&mut scheduled, 0);

  let walked: AlifeState = stepped(&mut scheduled, 0);
  let idle: AlifeState = stepped(&mut ObjectRegistry::default(), 0);

  assert_ne!(walked.schedule, idle.schedule);
  assert_eq!(walked.until_update, idle.until_update);
  assert_ne!(StateHasher::hash_of(&walked), StateHasher::hash_of(&idle));

  let mut moved: AlifeSchedule = AlifeSchedule::default();

  moved.take_due(&scheduled, 1);
  assert_ne!(
    StateHasher::hash_of(&moved),
    StateHasher::hash_of(&AlifeSchedule::default())
  );
}

/// The last update's reports are told to readers and never read back, so they are not digested.
#[test]
fn leaves_its_reports_out() {
  let reported: AlifeState = AlifeState {
    last_switch: AlifeSwitchReport {
      tick: Some(7),
      swept: 3,
      went_online: 1,
      went_offline: 1,
    },
    last_schedule: AlifeScheduleReport {
      tick: Some(7),
      updated: 2,
    },
    ..AlifeState::default()
  };

  assert_ne!(reported, AlifeState::default());
  assert_eq!(
    StateHasher::hash_of(&reported),
    StateHasher::hash_of(&AlifeState::default())
  );
}
