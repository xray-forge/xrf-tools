use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectRegistry, ObjectSwitching};
use xrf_math::glam::Vec3;

use crate::alife::Alife;
use crate::alife_config::AlifeConfig;
use crate::alife_context::AlifeContext;
use crate::alife_state::AlifeState;
use crate::alife_status::AlifeStatus;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::{AlifeHooks, AlifeListener};
use crate::settings::alife_settings::AlifeSettings;
use crate::switch::alife_switch_direction::AlifeSwitchDirection;
use crate::switch::alife_switch_report::AlifeSwitchReport;
use crate::tests::fixtures::{LEVEL, id, object, registry, schedule};

/// Step run input: tick range, actor level and actor position.
struct Run {
  from: u64,
  ticks: u64,
  level: Option<u8>,
  actor_x: f32,
}

impl Run {
  /// Creates a run of `ticks` ticks from `from` on the test level, with the actor at `actor_x`.
  fn on_level(from: u64, ticks: u64, actor_x: f32) -> Self {
    Self {
      from,
      ticks,
      level: Some(LEVEL),
      actor_x,
    }
  }
}

/// Steps A-Life by `config` over `state` and `run` in 10 ms ticks, returning the sweep ticks.
fn run(alife: (&AlifeConfig, &mut AlifeState), objects: &mut ObjectRegistry, run: Run) -> Vec<u64> {
  run_with(alife, objects, (&AlifeHooks::default(), run)).swept
}

/// Run output: sweep ticks and events in order.
struct Ran {
  swept: Vec<u64>,
  told: Vec<AlifeEvent>,
}

/// Steps A-Life by `config` over `state` and `run` with `hooks`.
fn run_with(
  (config, state): (&AlifeConfig, &mut AlifeState),
  objects: &mut ObjectRegistry,
  (hooks, run): (&AlifeHooks, Run),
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
        config,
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
  let config: AlifeConfig = AlifeConfig::default();
  let mut state: AlifeState = AlifeState::default();

  assert_eq!(
    run((&config, &mut state), &mut objects, Run::on_level(0, 1, 0.0)),
    vec![0]
  );
  assert!(objects.is_online(id(0)));

  // The actor walks away at once, but the object stays online until the next update, 265 ms later: 27 ticks of 10 ms.
  run((&config, &mut state), &mut objects, Run::on_level(1, 26, 1_000.0));
  assert!(objects.is_online(id(0)));

  run((&config, &mut state), &mut objects, Run::on_level(27, 1, 1_000.0));
  assert!(!objects.is_online(id(0)));
}

#[test]
fn tells_where_it_stands_over_its_registry() {
  let mut objects: ObjectRegistry = registry(vec![
    object(100.0, ObjectSwitching::ByDistance),
    object(1_000.0, ObjectSwitching::ByDistance),
  ]);
  let config: AlifeConfig = AlifeConfig::default();
  let mut state: AlifeState = AlifeState::default();

  run((&config, &mut state), &mut objects, Run::on_level(0, 3, 0.0));

  let status: AlifeStatus = state.get_status(&config, &objects);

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
  let config: AlifeConfig = AlifeConfig {
    settings,
    ..AlifeConfig::default()
  };
  let mut state: AlifeState = AlifeState::default();

  for index in 0..4 {
    schedule(&mut objects, index);
  }

  // Updates at ticks 0, 27 and 54: one object each, in id order.
  run((&config, &mut state), &mut objects, Run::on_level(0, 60, 0.0));

  let stamps: Vec<Option<u64>> = (0..4)
    .map(|index| objects.get_schedules().get(id(index)).and_then(|row| row.updated))
    .collect();

  assert_eq!(stamps, vec![Some(0), Some(27), Some(54), None]);
  assert_eq!(state.last_schedule.updated, 1);
}

#[test]
fn tells_the_tick_its_last_sweep_and_schedule_ran_at() {
  let mut objects: ObjectRegistry = registry(vec![object(100.0, ObjectSwitching::ByDistance)]);
  let config: AlifeConfig = AlifeConfig::default();
  let mut state: AlifeState = AlifeState::default();

  assert_eq!(state.last_switch.tick, None, "no sweep before the first step");
  assert_eq!(state.last_schedule.tick, None);

  // Updates at ticks 0 and 27; the steps between leave the reports as the update left them.
  run((&config, &mut state), &mut objects, Run::on_level(0, 30, 0.0));

  assert_eq!(state.last_switch.tick, Some(27));
  assert_eq!(state.last_schedule.tick, Some(27));
  assert_eq!(state.last_switch.swept, 1);

  // While the actor is on no level the graph holds, the switch rests and says so; the schedule goes on.
  run(
    (&config, &mut state),
    &mut objects,
    Run {
      level: None,
      ..Run::on_level(30, 30, 0.0)
    },
  );

  assert_eq!(state.last_switch.tick, None);
  assert_eq!(state.last_schedule.tick, Some(54));

  // Every reader shows them as the status says them.
  assert_eq!(
    state.get_status(&config, &objects).describe_update(),
    [
      "The switch has not swept: no update yet, or the actor is on no level the graph holds",
      "The schedule at tick 54 updated 0 offline"
    ]
  );
}

#[test]
fn rests_the_switch_while_the_actor_is_on_no_level_the_graph_holds_but_not_offline_life() {
  let mut objects: ObjectRegistry = registry(vec![object(1.0, ObjectSwitching::ByDistance)]);
  let config: AlifeConfig = AlifeConfig::default();
  let mut state: AlifeState = AlifeState::default();

  schedule(&mut objects, 0);
  run(
    (&config, &mut state),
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
  let config: AlifeConfig = AlifeConfig::default();
  let mut state: AlifeState = AlifeState::default();

  // On another level the object is not the switch's to bring online; back on its own, at the next update, it is.
  run(
    (&config, &mut state),
    &mut objects,
    Run {
      level: Some(LEVEL + 1),
      ..Run::on_level(0, 1, 0.0)
    },
  );
  assert!(!objects.is_online(id(0)));

  run((&config, &mut state), &mut objects, Run::on_level(1, 27, 0.0));
  assert!(objects.is_online(id(0)));
}

#[test]
fn tells_its_event_hook_then_the_game_each_switch_once_the_update_is_done() {
  let mut objects: ObjectRegistry = registry(vec![
    object(10.0, ObjectSwitching::ByDistance),
    object(20.0, ObjectSwitching::ByDistance),
  ]);
  let config: AlifeConfig = AlifeConfig::default();
  let mut state: AlifeState = AlifeState::default();
  let mut hooks: AlifeHooks = AlifeHooks::default();
  let heard: Arc<Mutex<Vec<usize>>> = Arc::new(Mutex::new(Vec::new()));
  let listener: Arc<Mutex<Vec<usize>>> = Arc::clone(&heard);

  // The listener reads the registry as the update left it: both online by the first event it hears.
  hooks
    .on_switched
    .replace(Arc::new(move |objects: &ObjectRegistry, _: &AlifeEvent| {
      if let Ok(mut heard) = listener.lock() {
        heard.push(objects.get_online().len());
      }
    }) as Arc<AlifeListener>);

  let ran: Ran = run_with((&config, &mut state), &mut objects, (&hooks, Run::on_level(0, 1, 0.0)));
  let online = |index: u32| AlifeEvent::Switched {
    id: id(index),
    direction: AlifeSwitchDirection::Online,
  };

  assert_eq!(ran.told, vec![online(0), online(1)]);
  assert_eq!(heard.lock().map(|heard| heard.clone()).ok(), Some(vec![2, 2]));
}
