use std::sync::Arc;

use xrf_game_graph::GraphVertexId;
use xrf_game_hooks::EventBuffer;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry, ObjectSwitching, TeleportCause};
use xrf_math::glam::Vec3;

use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::{AlifeHooks, AlifeSwitchGuard};
use crate::settings::alife_settings::AlifeSettings;
use crate::switch::alife_switch::AlifeSwitch;
use crate::switch::alife_switch_direction::AlifeSwitchDirection;
use crate::switch::alife_switch_report::AlifeSwitchReport;
use crate::tests::fixtures::{LEVEL, OTHER_LEVEL, id, object, registry};

fn sweep_with(objects: &mut ObjectRegistry, hooks: &AlifeHooks, actor_x: f32) -> Vec<AlifeEvent> {
  let mut events: EventBuffer<AlifeEvent> = EventBuffer::default();

  AlifeSwitch::sweep(
    objects,
    hooks,
    &mut events,
    LEVEL,
    Vec3::new(actor_x, 0.0, 0.0),
    &AlifeSettings::default(),
    1,
  );

  events.drain().collect()
}

fn sweep(objects: &mut ObjectRegistry, actor_x: f32) -> AlifeSwitchReport {
  AlifeSwitch::sweep(
    objects,
    &AlifeHooks::default(),
    &mut EventBuffer::default(),
    LEVEL,
    Vec3::new(actor_x, 0.0, 0.0),
    &AlifeSettings::default(),
    1,
  )
}

fn switched(index: u32, direction: AlifeSwitchDirection) -> AlifeEvent {
  AlifeEvent::Switched {
    id: id(index),
    direction,
  }
}

#[test]
fn switches_a_squad_by_its_nearest_member_with_all_its_members() {
  // The squad's own record is far away, and its members are at 100 m and 300 m.
  let mut objects: ObjectRegistry = registry(vec![
    object(5_000.0, ObjectSwitching::Group),
    object(100.0, ObjectSwitching::ByDistance),
    object(300.0, ObjectSwitching::ByDistance),
    object(4_000.0, ObjectSwitching::Group),
  ]);

  objects.join_group(id(0), id(1));
  objects.join_group(id(0), id(2));

  let report: AlifeSwitchReport = sweep(&mut objects, 0.0);

  // Members count through their squad, and an empty squad does not count.
  assert_eq!(report.swept, 1);
  assert_eq!(report.went_online, 1);
  assert!(objects.is_online(id(0)) && objects.is_online(id(1)) && objects.is_online(id(2)));
  assert!(!objects.is_online(id(3)));

  // From 150 m back, the nearer member is 250 m away, beyond the offline distance, and the other 450 m.
  sweep(&mut objects, -150.0);
  assert!(objects.get_online().is_empty());
}

#[test]
fn goes_online_within_135_metres_and_offline_beyond_165_keeping_either_state_between() {
  let mut objects: ObjectRegistry = registry(vec![
    object(134.0, ObjectSwitching::ByDistance),
    object(150.0, ObjectSwitching::ByDistance),
    object(166.0, ObjectSwitching::ByDistance),
  ]);
  let report: AlifeSwitchReport = sweep(&mut objects, 0.0);

  assert_eq!(report.swept, 3);
  assert_eq!(report.went_online, 1);
  assert!(objects.is_online(id(0)));
  assert!(!objects.is_online(id(1)) && !objects.is_online(id(2)));

  // The actor is 20 m closer: 114, 130 and 146 m away.
  sweep(&mut objects, 20.0);
  assert!(objects.is_online(id(0)) && objects.is_online(id(1)));
  assert!(!objects.is_online(id(2)));

  // Back at the start, 150 m is between the two distances, so the online one stays online.
  sweep(&mut objects, 0.0);
  assert!(objects.is_online(id(1)));

  // 40 m farther back, it is 174 m away, beyond the offline distance.
  let report: AlifeSwitchReport = sweep(&mut objects, -24.0);

  assert!(!objects.is_online(id(1)));
  assert_eq!(report.went_offline, 1);
}

#[test]
fn keeps_restrictors_online_and_unswitchable_objects_offline_wherever_they_stand() {
  let mut objects: ObjectRegistry = registry(vec![
    object(5_000.0, ObjectSwitching::AlwaysOnline),
    object(1.0, ObjectSwitching::AlwaysOffline),
    object(1.0, ObjectSwitching::Never),
    object(1.0, ObjectSwitching::Group),
  ]);

  sweep(&mut objects, 0.0);

  assert!(objects.is_online(id(0)));
  assert!(!objects.is_online(id(1)) && !objects.is_online(id(2)) && !objects.is_online(id(3)));
}

#[test]
fn brings_a_dead_creature_online_wherever_it_lies_and_never_takes_it_offline() {
  let mut objects: ObjectRegistry = registry(vec![object(5_000.0, ObjectSwitching::ByDistance)]);

  objects.set_creature(id(0), ObjectCreature { health: 0.0 });

  sweep(&mut objects, 0.0);
  assert!(objects.is_online(id(0)));

  sweep(&mut objects, -10_000.0);
  assert!(objects.is_online(id(0)));
}

#[test]
fn weighs_only_the_current_level_and_what_nothing_holds_which_goes_with_its_holder() {
  let mut objects: ObjectRegistry = registry(vec![
    object(10.0, ObjectSwitching::ByDistance),
    object(1.0, ObjectSwitching::ByDistance),
    object(10_000.0, ObjectSwitching::ByDistance),
  ]);

  objects.teleport_to(
    id(1),
    ObjectPlace {
      position: Vec3::X,
      direction: Vec3::ZERO,
      level: Some(OTHER_LEVEL),
      game_vertex: Some(GraphVertexId::of_index(0)),
      level_vertex: Some(0),
    },
    TeleportCause::Pose,
  );
  objects.transfer(id(2), Some(id(0)), 0);

  let report: AlifeSwitchReport = sweep(&mut objects, 0.0);

  assert_eq!(report.swept, 1);
  assert!(objects.is_online(id(0)));
  assert!(!objects.is_online(id(1)));
  // Its holder is online, so it is too, although it is 10 km away.
  assert!(objects.is_online(id(2)));
}

#[test]
fn tells_each_object_that_switches_in_id_order_with_what_goes_with_it() {
  let mut objects: ObjectRegistry = registry(vec![
    object(10.0, ObjectSwitching::ByDistance),
    object(500.0, ObjectSwitching::ByDistance),
    object(20.0, ObjectSwitching::ByDistance),
    object(10.0, ObjectSwitching::ByDistance),
  ]);
  let hooks: AlifeHooks = AlifeHooks::default();

  // Object 3 holds object 1, whose event comes between those of 0 and 2.
  objects.transfer(id(1), Some(id(3)), 0);

  assert_eq!(
    sweep_with(&mut objects, &hooks, 0.0),
    vec![
      switched(0, AlifeSwitchDirection::Online),
      switched(1, AlifeSwitchDirection::Online),
      switched(2, AlifeSwitchDirection::Online),
      switched(3, AlifeSwitchDirection::Online),
    ]
  );
  assert_eq!(sweep_with(&mut objects, &hooks, 0.0), Vec::new());
  assert_eq!(sweep_with(&mut objects, &hooks, -1_000.0).len(), 4);
}

#[test]
fn asks_the_guards_a_script_put_in_place_of_the_defaults() {
  let mut objects: ObjectRegistry = registry(vec![
    object(10.0, ObjectSwitching::ByDistance),
    object(20.0, ObjectSwitching::ByDistance),
  ]);
  let mut hooks: AlifeHooks = AlifeHooks::default();
  let default: Arc<AlifeSwitchGuard> = hooks
    .can_switch_online
    .replace(Arc::new(|_: &ObjectRegistry, _: ObjectId| false) as Arc<AlifeSwitchGuard>);

  // Object 1 may not go online, and the others follow the default.
  hooks
    .can_switch_online
    .replace(
      Arc::new(move |objects: &ObjectRegistry, object: ObjectId| object != id(1) && default(objects, object))
        as Arc<AlifeSwitchGuard>,
    );

  assert_eq!(
    sweep_with(&mut objects, &hooks, 0.0),
    vec![switched(0, AlifeSwitchDirection::Online)]
  );
  assert!(!objects.is_online(id(1)));
}
