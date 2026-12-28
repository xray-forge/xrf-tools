use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_game_graph::LevelId;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectRegistry, ObjectSwitching};
use xrf_math::glam::Vec3;

use crate::alife::Alife;
use crate::alife_context::AlifeContext;
use crate::alife_state::AlifeState;
use crate::alife_status::AlifeStatus;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::{AlifeHooks, AlifeListener};
use crate::settings::alife_settings::AlifeSettings;
use crate::switch::alife_switch_direction::AlifeSwitchDirection;
use crate::switch::alife_switch_report::AlifeSwitchReport;
use crate::tests::fixtures::{LEVEL, OTHER_LEVEL, id, object, registry, schedule};

struct Run {
  from: u64,
  ticks: u64,
  level: Option<LevelId>,
  actor_x: f32,
}

impl Run {
  fn on_level(from: u64, ticks: u64, actor_x: f32) -> Self {
    Self {
      from,
      ticks,
      level: Some(*LEVEL),
      actor_x,
    }
  }
}

fn run(settings: &AlifeSettings, state: &mut AlifeState, objects: &mut ObjectRegistry, run: Run) -> Vec<u64> {
  run_with(settings, state, objects, &AlifeHooks::default(), run).swept
}

struct Ran {
  swept: Vec<u64>,
  told: Vec<AlifeEvent>,
}

fn run_with(
  settings: &AlifeSettings,
  state: &mut AlifeState,
  objects: &mut ObjectRegistry,
  hooks: &AlifeHooks,
  run: Run,
) -> Ran {
  let mut swept: Vec<u64> = Vec::new();
  let mut told: Vec<AlifeEvent> = Vec::new();

  for tick in run.from..run.from + run.ticks {
    let time: LoopTime = LoopTime {
      tick,
      ..LoopTime::new(Duration::from_millis(10))
    };
    let before: AlifeSwitchReport = state.last_switch;

    Alife::step(
      &time,
      AlifeContext {
        settings,
        state,
        objects,
        hooks,
        level: run.level,
        actor: Vec3::new(run.actor_x, 0.0, 0.0),
        events: &mut told,
      },
    )
    .expect("A-Life steps");

    if tick == 0 || state.last_switch != before {
      swept.push(tick);
    }
  }

  Ran { swept, told }
}

#[test]
fn sweeps_at_the_first_step_then_once_an_update_interval() {
  let mut objects: ObjectRegistry = registry(vec![object(100.0, ObjectSwitching::ByDistance)]);
  let settings: AlifeSettings = AlifeSettings::default();
  let mut state: AlifeState = AlifeState::default();

  assert_eq!(
    run(&settings, &mut state, &mut objects, Run::on_level(0, 1, 0.0)),
    vec![0]
  );
  assert!(objects.is_online(id(0)));

  // The actor leaves at once, but the object stays online until the next update 265 ms later: 27 ticks of 10 ms.
  run(&settings, &mut state, &mut objects, Run::on_level(1, 26, 1_000.0));
  assert!(objects.is_online(id(0)));

  run(&settings, &mut state, &mut objects, Run::on_level(27, 1, 1_000.0));
  assert!(!objects.is_online(id(0)));
}

#[test]
fn tells_where_it_stands_over_its_registry() {
  let mut objects: ObjectRegistry = registry(vec![
    object(100.0, ObjectSwitching::ByDistance),
    object(1_000.0, ObjectSwitching::ByDistance),
  ]);
  let settings: AlifeSettings = AlifeSettings::default();
  let mut state: AlifeState = AlifeState::default();

  run(&settings, &mut state, &mut objects, Run::on_level(0, 3, 0.0));

  let status: AlifeStatus = state.get_status(&settings, &objects);

  assert_eq!(status.objects, 2);
  assert_eq!(status.online, 1);
  assert_eq!(status.squads, 0);
  assert_eq!(status.last_switch, state.last_switch);
  assert_eq!(status.until_update, state.until_update);
  assert!(status.online_distance < status.offline_distance);
}

#[test]
fn updates_offline_objects_once_an_update_interval_after_the_sweep() {
  let mut objects: ObjectRegistry = registry(vec![object(1_000.0, ObjectSwitching::ByDistance); 4]);
  let settings: AlifeSettings = AlifeSettings {
    objects_per_update: 1,
    ..AlifeSettings::default()
  };
  let mut state: AlifeState = AlifeState::default();

  for index in 0..4 {
    schedule(&mut objects, index);
  }

  // Updates run at ticks 0, 27 and 54, with one object each in id order.
  run(&settings, &mut state, &mut objects, Run::on_level(0, 60, 0.0));

  let stamps: Vec<Option<u64>> = (0..4)
    .map(|index| objects.get_schedules().get(id(index)).and_then(|row| row.updated))
    .collect();

  assert_eq!(stamps, vec![Some(0), Some(27), Some(54), None]);
  assert_eq!(state.last_schedule.updated, 1);
}

#[test]
fn tells_the_tick_its_last_sweep_and_schedule_ran_at() {
  let mut objects: ObjectRegistry = registry(vec![object(100.0, ObjectSwitching::ByDistance)]);
  let settings: AlifeSettings = AlifeSettings::default();
  let mut state: AlifeState = AlifeState::default();

  assert_eq!(state.last_switch.tick, None, "no sweep before the first step");
  assert_eq!(state.last_schedule.tick, None);

  // Updates run at ticks 0 and 27, and the steps between keep the reports.
  run(&settings, &mut state, &mut objects, Run::on_level(0, 30, 0.0));

  assert_eq!(state.last_switch.tick, Some(27));
  assert_eq!(state.last_schedule.tick, Some(27));
  assert_eq!(state.last_switch.swept, 1);

  // While the actor is on no level of the graph, the switch rests and the schedule continues.
  run(
    &settings,
    &mut state,
    &mut objects,
    Run {
      level: None,
      ..Run::on_level(30, 30, 0.0)
    },
  );

  assert_eq!(state.last_switch.tick, None);
  assert_eq!(state.last_schedule.tick, Some(54));

  assert_eq!(
    state.get_status(&settings, &objects).describe_update(),
    [
      "The switch has not swept: no update yet, or the actor is on no level the graph holds",
      "The schedule at tick 54 updated 0 offline"
    ]
  );
}

#[test]
fn rests_the_switch_while_the_actor_is_on_no_level_the_graph_holds_but_not_offline_life() {
  let mut objects: ObjectRegistry = registry(vec![object(1.0, ObjectSwitching::ByDistance)]);
  let settings: AlifeSettings = AlifeSettings::default();
  let mut state: AlifeState = AlifeState::default();

  schedule(&mut objects, 0);
  run(
    &settings,
    &mut state,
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
  let settings: AlifeSettings = AlifeSettings::default();
  let mut state: AlifeState = AlifeState::default();

  // An object on another level is not swept. Back on the current one it goes online at the next update.
  run(
    &settings,
    &mut state,
    &mut objects,
    Run {
      level: Some(*OTHER_LEVEL),
      ..Run::on_level(0, 1, 0.0)
    },
  );
  assert!(!objects.is_online(id(0)));

  run(&settings, &mut state, &mut objects, Run::on_level(1, 27, 0.0));
  assert!(objects.is_online(id(0)));
}

#[test]
fn tells_its_event_hook_then_the_game_each_switch_once_the_update_is_done() {
  let mut objects: ObjectRegistry = registry(vec![
    object(10.0, ObjectSwitching::ByDistance),
    object(20.0, ObjectSwitching::ByDistance),
  ]);
  let settings: AlifeSettings = AlifeSettings::default();
  let mut state: AlifeState = AlifeState::default();
  let mut hooks: AlifeHooks = AlifeHooks::default();
  let heard: Arc<Mutex<Vec<usize>>> = Arc::new(Mutex::new(Vec::new()));
  let listener: Arc<Mutex<Vec<usize>>> = Arc::clone(&heard);

  // Both objects are already online at the first event, since events follow the update's writes.
  hooks
    .on_switched
    .replace(Arc::new(move |objects: &ObjectRegistry, _: &AlifeEvent| {
      if let Ok(mut heard) = listener.lock() {
        heard.push(objects.get_online().len());
      }
    }) as Arc<AlifeListener>);

  let ran: Ran = run_with(&settings, &mut state, &mut objects, &hooks, Run::on_level(0, 1, 0.0));
  let online = |index: u32| AlifeEvent::Switched {
    id: id(index),
    direction: AlifeSwitchDirection::Online,
  };

  assert_eq!(ran.told, vec![online(0), online(1)]);
  assert_eq!(heard.lock().map(|heard| heard.clone()).ok(), Some(vec![2, 2]));
}
