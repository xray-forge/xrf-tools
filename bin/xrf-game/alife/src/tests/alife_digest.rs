use std::time::Duration;

use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectRegistry, ObjectSwitching, StateHasher};
use xrf_math::glam::Vec3;

use crate::alife::Alife;
use crate::alife_context::AlifeContext;
use crate::alife_data::AlifeData;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::AlifeHooks;
use crate::schedule::alife_schedule::AlifeSchedule;
use crate::settings::alife_settings::AlifeSettings;
use crate::tests::fixtures::{LEVEL, object, registry, schedule};

/// A-Life of Call of Pripyat's settings over no data.
fn alife() -> Alife {
  Alife::new(AlifeSettings::default(), AlifeData::default())
}

/// A-Life stepped once at `tick` over `objects`, the actor at the origin of the tests' level: an update.
fn stepped(mut alife: Alife, objects: &mut ObjectRegistry, tick: u64) -> Alife {
  let hooks: HookRegistry = AlifeHooks::of_defaults().expect("A-Life's hooks");
  let mut events: Vec<AlifeEvent> = Vec::new();

  alife
    .step(
      &LoopTime {
        tick,
        ..LoopTime::new(Duration::from_millis(10))
      },
      AlifeContext {
        objects,
        hooks: &hooks,
        level: Some(LEVEL),
        actor: Vec3::ZERO,
        events: &mut events,
      },
    )
    .expect("A-Life steps");

  alife
}

#[test]
fn moves_with_the_time_to_its_next_update() {
  let updated: Alife = stepped(alife(), &mut ObjectRegistry::default(), 0);

  assert_ne!(updated.get_until_update(), alife().get_until_update());
  assert_ne!(StateHasher::hash_of(&updated), StateHasher::hash_of(&alife()));
}

/// Two updates at the same tick, one over an object the schedule takes and one over none: they agree but on where the
/// schedule's walk stands (and on the reports, which are left out).
#[test]
fn moves_with_where_the_schedules_walk_stands() {
  let mut scheduled: ObjectRegistry = registry(vec![object(1_000.0, ObjectSwitching::ByDistance)]);

  schedule(&mut scheduled, 0);

  let walked: Alife = stepped(alife(), &mut scheduled, 0);
  let idle: Alife = stepped(alife(), &mut ObjectRegistry::default(), 0);

  assert_ne!(walked.get_schedule(), idle.get_schedule());
  assert_eq!(walked.get_until_update(), idle.get_until_update());
  assert_ne!(StateHasher::hash_of(&walked), StateHasher::hash_of(&idle));

  let mut moved: AlifeSchedule = AlifeSchedule::default();

  moved.take_due(&scheduled, 1);
  assert_ne!(
    StateHasher::hash_of(&moved),
    StateHasher::hash_of(&AlifeSchedule::default())
  );
}

/// Its settings come from the configs at the game's start and no step writes them, so they are left out.
#[test]
fn leaves_its_settings_out() {
  let other: Alife = Alife::new(
    AlifeSettings {
      switch_distance: 50.0,
      objects_per_update: 1,
      ..AlifeSettings::default()
    },
    AlifeData::default(),
  );

  assert_ne!(other, alife());
  assert_eq!(StateHasher::hash_of(&other), StateHasher::hash_of(&alife()));
}
