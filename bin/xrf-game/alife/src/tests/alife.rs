use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectRegistry, ObjectSwitching};
use xrf_math::glam::Vec3;

use crate::alife::Alife;
use crate::alife_context::AlifeContext;
use crate::alife_data::AlifeData;
use crate::alife_status::AlifeStatus;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::{AlifeHooks, AlifeListener};
use crate::settings::alife_settings::AlifeSettings;
use crate::switch::alife_switch_direction::AlifeSwitchDirection;
use crate::tests::fixtures::{LEVEL, id, object, registry, schedule};

/// What a run of A-Life's steps is given: the ticks it runs, the level the actor is on and where it stands.
struct Run {
  from: u64,
  ticks: u64,
  level: Option<u8>,
  actor_x: f32,
}

impl Run {
  /// `ticks` ticks from `from` on the objects' level, the actor at `actor_x`.
  fn on_level(from: u64, ticks: u64, actor_x: f32) -> Self {
    Self {
      from,
      ticks,
      level: Some(LEVEL),
      actor_x,
    }
  }
}

/// Steps A-Life `run.ticks` ticks of 10 ms from tick `run.from`, answering the ticks a sweep ran at.
fn run(alife: &mut Alife, objects: &mut ObjectRegistry, run: Run) -> Vec<u64> {
  let hooks: HookRegistry = AlifeHooks::of_defaults().expect("A-Life's hooks");

  run_with(alife, objects, &hooks, run).swept
}

/// What a run did: the ticks a sweep ran at, and what A-Life told, in order.
struct Ran {
  swept: Vec<u64>,
  told: Vec<AlifeEvent>,
}

/// Steps A-Life as `run` does through `hooks`.
fn run_with(alife: &mut Alife, objects: &mut ObjectRegistry, hooks: &HookRegistry, run: Run) -> Ran {
  let mut swept: Vec<u64> = Vec::new();
  let mut told: Vec<AlifeEvent> = Vec::new();

  for tick in run.from..run.from + run.ticks {
    let time: LoopTime = LoopTime {
      tick,
      ..LoopTime::new(Duration::from_millis(10))
    };
    let before = *alife.get_last_switch();

    alife
      .step(
        &time,
        AlifeContext {
          objects,
          hooks,
          level: run.level,
          actor: Vec3::new(run.actor_x, 0.0, 0.0),
          events: &mut told,
        },
      )
      .expect("A-Life steps");

    if tick == 0 || *alife.get_last_switch() != before {
      swept.push(tick);
    }
  }

  Ran { swept, told }
}

#[test]
fn sweeps_at_the_first_step_then_once_an_update_interval() {
  let mut objects: ObjectRegistry = registry(vec![object(100.0, ObjectSwitching::ByDistance)]);
  let mut alife: Alife = Alife::new(AlifeSettings::default(), AlifeData::default());

  assert_eq!(run(&mut alife, &mut objects, Run::on_level(0, 1, 0.0)), vec![0]);
  assert!(objects.is_online(id(0)));

  // The actor walks away at once, but the object stays online until the next update, 265 ms later: 27 ticks of 10 ms.
  run(&mut alife, &mut objects, Run::on_level(1, 26, 1_000.0));
  assert!(objects.is_online(id(0)));

  run(&mut alife, &mut objects, Run::on_level(27, 1, 1_000.0));
  assert!(!objects.is_online(id(0)));
}

#[test]
fn tells_where_it_stands_over_its_registry() {
  let mut objects: ObjectRegistry = registry(vec![
    object(100.0, ObjectSwitching::ByDistance),
    object(1_000.0, ObjectSwitching::ByDistance),
  ]);
  let mut alife: Alife = Alife::new(AlifeSettings::default(), AlifeData::default());

  run(&mut alife, &mut objects, Run::on_level(0, 3, 0.0));

  let status: AlifeStatus = alife.get_status(&objects);

  assert_eq!(status.objects, 2);
  assert_eq!(status.online, 1);
  assert_eq!(status.squads, 0);
  assert_eq!(status.last_switch, *alife.get_last_switch());
  assert_eq!(status.until_update, alife.get_until_update());
  assert!(status.online_distance < status.offline_distance);
}

#[test]
fn updates_offline_objects_once_an_update_interval_after_the_sweep() {
  let mut objects: ObjectRegistry = registry(vec![object(1_000.0, ObjectSwitching::ByDistance); 4]);
  let settings: AlifeSettings = AlifeSettings {
    objects_per_update: 1,
    ..AlifeSettings::default()
  };
  let mut alife: Alife = Alife::new(settings, AlifeData::default());

  for index in 0..4 {
    schedule(&mut objects, index);
  }

  // Updates at ticks 0, 27 and 54: one object each, in id order.
  run(&mut alife, &mut objects, Run::on_level(0, 60, 0.0));

  let stamps: Vec<Option<u64>> = (0..4)
    .map(|index| objects.get_schedules().get(id(index)).and_then(|row| row.updated))
    .collect();

  assert_eq!(stamps, vec![Some(0), Some(27), Some(54), None]);
  assert_eq!(alife.get_last_schedule().updated, 1);
}

#[test]
fn tells_the_tick_its_last_sweep_and_schedule_ran_at() {
  let mut objects: ObjectRegistry = registry(vec![object(100.0, ObjectSwitching::ByDistance)]);
  let mut alife: Alife = Alife::new(AlifeSettings::default(), AlifeData::default());

  assert_eq!(alife.get_last_switch().tick, None, "no sweep before the first step");
  assert_eq!(alife.get_last_schedule().tick, None);

  // Updates at ticks 0 and 27; the steps between leave the reports as the update left them.
  run(&mut alife, &mut objects, Run::on_level(0, 30, 0.0));

  assert_eq!(alife.get_last_switch().tick, Some(27));
  assert_eq!(alife.get_last_schedule().tick, Some(27));
  assert_eq!(alife.get_last_switch().swept, 1);

  // While the actor is on no level the graph holds, the switch rests and says so; the schedule goes on.
  run(
    &mut alife,
    &mut objects,
    Run {
      level: None,
      ..Run::on_level(30, 30, 0.0)
    },
  );

  assert_eq!(alife.get_last_switch().tick, None);
  assert_eq!(alife.get_last_schedule().tick, Some(54));

  // Every reader shows them as the status says them.
  assert_eq!(
    alife.get_status(&objects).describe_update(),
    [
      "The switch has not swept: no update yet, or the actor is on no level the graph holds",
      "The schedule at tick 54 updated 0 offline"
    ]
  );
}

#[test]
fn rests_the_switch_while_the_actor_is_on_no_level_the_graph_holds_but_not_offline_life() {
  let mut objects: ObjectRegistry = registry(vec![object(1.0, ObjectSwitching::ByDistance)]);
  let mut alife: Alife = Alife::new(AlifeSettings::default(), AlifeData::default());

  schedule(&mut objects, 0);
  run(
    &mut alife,
    &mut objects,
    Run {
      level: None,
      ..Run::on_level(0, 100, 0.0)
    },
  );

  assert!(objects.get_online().is_empty());
  assert!(
    objects
      .get_schedules()
      .get(id(0))
      .is_some_and(|row| row.updated.is_some())
  );
}

#[test]
fn sweeps_whichever_level_each_step_names() {
  let mut objects: ObjectRegistry = registry(vec![object(10.0, ObjectSwitching::ByDistance)]);
  let mut alife: Alife = Alife::new(AlifeSettings::default(), AlifeData::default());

  // On another level the object is not the switch's to bring online; back on its own, at the next update, it is.
  run(
    &mut alife,
    &mut objects,
    Run {
      level: Some(LEVEL + 1),
      ..Run::on_level(0, 1, 0.0)
    },
  );
  assert!(!objects.is_online(id(0)));

  run(&mut alife, &mut objects, Run::on_level(1, 27, 0.0));
  assert!(objects.is_online(id(0)));
}

#[test]
fn tells_its_event_hook_then_the_game_each_switch_once_the_update_is_done() {
  let mut objects: ObjectRegistry = registry(vec![
    object(10.0, ObjectSwitching::ByDistance),
    object(20.0, ObjectSwitching::ByDistance),
  ]);
  let mut alife: Alife = Alife::new(AlifeSettings::default(), AlifeData::default());
  let mut hooks: HookRegistry = AlifeHooks::of_defaults().expect("A-Life's hooks");
  let heard: Arc<Mutex<Vec<usize>>> = Arc::new(Mutex::new(Vec::new()));
  let listener: Arc<Mutex<Vec<usize>>> = Arc::clone(&heard);

  // The listener reads the registry as the update left it: both online by the first event it hears.
  hooks
    .replace(
      AlifeHooks::ON_SWITCHED.name,
      Arc::new(move |objects: &ObjectRegistry, _: &AlifeEvent| {
        if let Ok(mut heard) = listener.lock() {
          heard.push(objects.get_online().len());
        }
      }) as Arc<AlifeListener>,
    )
    .expect("the default to replace");

  let ran = run_with(&mut alife, &mut objects, &hooks, Run::on_level(0, 1, 0.0));
  let online = |index: u32| AlifeEvent::Switched {
    id: id(index),
    direction: AlifeSwitchDirection::Online,
  };

  assert_eq!(ran.told, vec![online(0), online(1)]);
  assert_eq!(heard.lock().map(|heard| heard.clone()).ok(), Some(vec![2, 2]));
}
