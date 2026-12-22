use std::sync::Arc;

use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, TeleportCause};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::formation::formation_context::FormationContext;
use crate::formation::formation_offset::FormationOffset;
use crate::formation::formation_slot::FormationSlot;
use crate::formation::formation_slots::FormationSlots;
use crate::formation::formation_type::FormationType;
use crate::goal::move_goal::MoveGoal;
use crate::patrol::patrol_command::PatrolCommand;
use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route::PatrolRoute;
use crate::patrol::patrol_route_type::PatrolRouteType;
use crate::tests::fixtures::{LEVEL, World, create, create_field, create_squad, ground_vertex};

/// Creates an online living stalker at `x` metres along `+x` on the test level.
fn stalker(world: &mut World, x: f32) -> ObjectId {
  create(
    &mut world.objects,
    "stalker",
    ClsId::AiStlS,
    Vec3::new(x, 0.0, 0.0),
    LEVEL,
  )
}

/// Applies a follow of `object`, a creature or squad, along `patrol`.
fn follow(world: &mut World, object: ObjectId, patrol: &str) -> Result<(), PatrolError> {
  world.follow(object, patrol, PatrolRouteType::Continue)
}

/// Lists the followers with a slot and their slot indices, in id order.
fn list_slots(slots: &Store<FormationSlot, Online>) -> Vec<(ObjectId, u8)> {
  slots.iter().map(|(id, slot)| (id, slot.index)).collect()
}

/// Returns where `id` is sent; `None` for one no source sends.
fn get_goal(world: &World, id: ObjectId) -> Option<Vec3> {
  world.find_goal(id).map(|goal| goal.position)
}

/// Returns the speed `id` is sent at; `None` for one no source sends.
fn get_speed(world: &World, id: ObjectId) -> Option<f32> {
  world.find_goal(id).map(|goal| goal.speed)
}

/// Creates a route walking to `position` at a stalker's walk.
fn walk_to(position: Vec3) -> PatrolRoute {
  PatrolRoute {
    patrol: Arc::from("by hand"),
    point: 0,
    previous: None,
    route_type: PatrolRouteType::Continue,
    goal: MoveGoal {
      position,
      speed: 1.1,
      acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
      level_vertex: Some(ground_vertex(position)),
      is_stop: true,
    },
  }
}

/// Places `id` at `position` facing along `travel`.
fn place(world: &mut World, id: ObjectId, position: Vec3, travel: Vec3) {
  let standing: ObjectPlace = world.objects.get_place(id).expect("a place");

  assert!(world.objects.teleport_to(
    id,
    ObjectPlace {
      position,
      direction: ObjectPlace::get_facing(travel),
      ..standing
    },
    TeleportCause::Pose,
  ));
}

#[test]
fn lays_the_back_formation_out_as_its_six_slots_in_xr_patrol() {
  let expected: [(f32, f32); 6] = [
    (0.3, 1.2),
    (-0.3, 2.4),
    (0.3, 3.6),
    (-0.3, 4.8),
    (0.3, 6.0),
    (-0.3, 7.2),
  ];
  let offsets: &[FormationOffset] = FormationType::Back.get_offsets();

  assert_eq!(offsets.len(), expected.len());

  for (offset, (side, distance)) in offsets.iter().zip(expected) {
    assert_eq!(
      *offset,
      FormationOffset {
        direction: Vec3::new(side, 0.0, -1.0),
        distance,
      }
    );
  }

  assert_eq!(FormationType::Back.get_offset(5), offsets.last());
  assert_eq!(FormationType::Back.get_offset(6), None);
  assert_eq!(FormationType::default(), FormationType::Back);
}

#[test]
fn turns_a_slot_with_the_commanders_heading_as_get_facing_reads_it() {
  let offset: &FormationOffset = FormationType::Back.get_offset(0).expect("a first slot");
  let length: f32 = (0.3_f32 * 0.3 + 1.0).sqrt();
  // In the commander's frame: 1.2 m along `(0.3, 0, -1)`, a little to `+x` of straight behind.
  let side: f32 = 0.3 / length * 1.2;
  let ahead: f32 = -1.0 / length * 1.2;
  let commander: Vec3 = Vec3::new(10.0, 2.0, 5.0);
  let at = |travel: Vec3| -> Vec3 {
    offset.get_position(&ObjectPlace {
      position: commander,
      direction: ObjectPlace::get_facing(travel),
      level: Some(LEVEL),
      game_vertex: None,
      level_vertex: None,
    })
  };

  // Facing `+z` the frame is the engine's; facing `+x`, straight behind is `-x` and the side is `-z`.
  assert!(at(Vec3::Z).abs_diff_eq(commander + Vec3::new(side, 0.0, ahead), 1e-5));
  assert!(at(Vec3::X).abs_diff_eq(commander + Vec3::new(ahead, 0.0, -side), 1e-5));

  for travel in [Vec3::Z, Vec3::X, Vec3::new(1.0, 0.0, 1.0), Vec3::new(-3.0, 0.0, -4.0)] {
    let forward: Vec3 = travel.normalize();
    let right: Vec3 = Vec3::new(forward.z, 0.0, -forward.x);
    let slot: Vec3 = at(travel) - commander;

    assert!(
      slot.abs_diff_eq(right * side + forward * ahead, 1e-5),
      "facing {travel} put the slot at {slot}"
    );
    assert!(slot.dot(forward) < 0.0, "behind");
    assert!((slot.length() - 1.2).abs() < 1e-5, "1.2 m off");
  }
}

#[test]
fn runs_to_catch_up_only_past_the_slots_distance_and_two_metres() {
  let offset: &FormationOffset = FormationType::Back.get_offset(0).expect("a first slot");

  assert!(!offset.is_far_behind(0.0));
  assert!(!offset.is_far_behind(3.2));
  assert!(offset.is_far_behind(3.21));

  // A follower 2 m from its walking commander walks, one 30 m off runs, and walks again once caught up.
  let mut world: World = World::new();
  let commander: ObjectId = stalker(&mut world, 0.5);
  let near: ObjectId = stalker(&mut world, 2.5);
  let far: ObjectId = stalker(&mut world, 30.5);
  let squad: ObjectId = create_squad(&mut world.objects, &[commander, near, far]);

  assert_eq!(follow(&mut world, squad, "line"), Ok(()));
  world.step();

  assert_eq!(get_speed(&world, near), Some(1.1));
  assert_eq!(get_speed(&world, far), Some(3.0));

  let commander_at: Vec3 = world.get_position(commander);

  place(&mut world, far, commander_at + Vec3::new(3.0, 0.0, 0.0), Vec3::Z);

  for _ in 0..100 {
    world.step();
  }

  assert_eq!(get_speed(&world, far), Some(1.1));
}

#[test]
fn sends_a_follower_at_once_then_once_a_second() {
  let mut world: World = World::new();
  let commander: ObjectId = stalker(&mut world, 0.0);
  let follower: ObjectId = stalker(&mut world, -3.0);

  // A commander walking by hand: a route and a place written here, and only the formation stepped.
  place(&mut world, commander, Vec3::ZERO, Vec3::Z);
  world
    .stores
    .routes
    .insert(commander, walk_to(Vec3::new(0.0, 0.0, 50.0)), world.time.tick);
  FormationSlots::assign(
    commander,
    &[follower],
    FormationContext {
      config: &world.config,
      stores: &mut world.stores,
      objects: &world.objects,
    },
    world.time.tick,
  );

  assert_eq!(get_goal(&world, follower), None);

  world.step_formation();

  let first: Vec3 = get_goal(&world, follower).expect("sent at once");
  let slot = |commander: Vec3| -> Vec3 {
    FormationType::Back
      .get_offset(0)
      .expect("a first slot")
      .get_position(&ObjectPlace {
        position: commander,
        direction: ObjectPlace::get_facing(Vec3::Z),
        level: Some(LEVEL),
        game_vertex: None,
        level_vertex: None,
      })
  };

  assert!(first.abs_diff_eq(slot(Vec3::ZERO), 1e-6));
  place(&mut world, commander, Vec3::new(0.0, 0.0, 4.0), Vec3::Z);

  for _ in 0..99 {
    world.step_formation();
  }

  assert_eq!(get_goal(&world, follower), Some(first), "not yet a second");

  world.step_formation();

  assert!(
    get_goal(&world, follower)
      .expect("a goal")
      .abs_diff_eq(slot(Vec3::new(0.0, 0.0, 4.0)), 1e-6),
    "sent again after a second"
  );
}

/// A slot a wall or a ledge parts from the commander is this side of it, on the commander's own ground.
#[test]
fn keeps_a_slot_on_the_ground_that_leads_to_it_from_the_commander() {
  // A wall along z two metres behind a commander facing `+z`, whose last slots lie past it.
  let mut world: World = World::on(create_field(Vec3::new(-5.0, 0.0, -5.0), 11, 11, |_, row| {
    (row != 3).then_some(0)
  }));
  let commander: ObjectId = stalker(&mut world, 0.0);
  let followers: Vec<ObjectId> = (1..=4).map(|x| stalker(&mut world, x as f32)).collect();

  place(&mut world, commander, Vec3::ZERO, Vec3::Z);
  world
    .stores
    .routes
    .insert(commander, walk_to(Vec3::new(0.0, 0.0, 5.0)), world.time.tick);
  FormationSlots::assign(
    commander,
    &followers,
    FormationContext {
      config: &world.config,
      stores: &mut world.stores,
      objects: &world.objects,
    },
    world.time.tick,
  );
  world.step_formation();

  let depths: Vec<f32> = followers
    .iter()
    .map(|id| get_goal(&world, *id).expect("a slot").z)
    .collect();

  assert!(depths[0] < -1.0, "behind: {depths:?}");
  assert!(
    depths[2..].iter().all(|depth| (depth + 1.5).abs() < 0.01),
    "at the wall: {depths:?}"
  );
}

#[test]
fn gives_a_squads_commander_the_route_and_each_member_that_can_follow_a_slot_in_member_order() {
  let mut world: World = World::new();
  let commander: ObjectId = stalker(&mut world, 0.5);
  let dead: ObjectId = stalker(&mut world, 1.0);
  let first: ObjectId = stalker(&mut world, 1.5);
  let held: ObjectId = stalker(&mut world, 2.0);
  let offline: ObjectId = stalker(&mut world, 2.5);
  let ghost: ObjectId = create(
    &mut world.objects,
    "ghost",
    ClsId::AiStlS,
    Vec3::new(3.0, 0.0, 0.0),
    LEVEL,
  );
  let dog: ObjectId = create(
    &mut world.objects,
    "dog",
    ClsId::SmDogS,
    Vec3::new(3.5, 0.0, 0.0),
    LEVEL,
  );
  let squad: ObjectId = create_squad(&mut world.objects, &[commander, dog, dead, held, offline, ghost, first]);

  // The first follower walked a route of its own before the squad's follow.
  assert_eq!(follow(&mut world, first, "loop"), Ok(()));
  world.objects.set_creature(dead, ObjectCreature { health: 0.0 });
  assert!(world.objects.transfer(held, Some(commander), 0));
  world.objects.take_offline(offline);
  world.apply_deferred();

  assert_eq!(follow(&mut world, squad, "line"), Ok(()));
  assert_eq!(
    world
      .stores
      .routes
      .iter()
      .map(|(id, route)| (id, route.patrol.as_ref()))
      .collect::<Vec<_>>(),
    [(commander, "line")]
  );
  assert_eq!(list_slots(&world.stores.slots), [(first, 1), (dog, 0)]);
  assert!(
    world
      .stores
      .slots
      .iter()
      .all(|(_, slot)| slot.commander == commander && slot.formation_type == FormationType::Back)
  );

  world.step();

  for id in [commander, dog, first] {
    assert!(world.find_goal(id).is_some(), "{id} walks");
  }

  for id in [dead, held, ghost] {
    assert_eq!(world.find_goal(id), None, "{id} stands");
  }

  // A follow given again starts the same slots afresh.
  assert_eq!(follow(&mut world, squad, "loop"), Ok(()));
  assert_eq!(list_slots(&world.stores.slots), [(first, 1), (dog, 0)]);
}

#[test]
fn stops_a_squad_ending_its_commanders_walk_and_releasing_every_slot() {
  let mut world: World = World::new();
  let commander: ObjectId = stalker(&mut world, 0.5);
  let first: ObjectId = stalker(&mut world, 1.5);
  let second: ObjectId = stalker(&mut world, 2.5);
  let squad: ObjectId = create_squad(&mut world.objects, &[commander, first, second]);

  assert_eq!(follow(&mut world, squad, "line"), Ok(()));

  for _ in 0..20 {
    world.step();
  }

  // A follower stopped alone leaves its slot; the squad's stop ends the rest.
  assert_eq!(
    world.apply(PatrolCommand::Stop {
      object: second.get_raw()
    }),
    Ok(())
  );
  assert_eq!(list_slots(&world.stores.slots), [(first, 0)]);
  assert_eq!(world.find_goal(second), None);
  assert_eq!(
    world.apply(PatrolCommand::Stop {
      object: squad.get_raw()
    }),
    Ok(())
  );
  assert!(world.stores.routes.is_empty());
  assert!(world.stores.slots.is_empty());

  world.step();

  assert!(world.stores.paths.is_empty());
}

/// A way a commander stops leading, by name.
struct CommanderEnd {
  name: &'static str,
  end: fn(&mut World, ObjectId),
}

#[test]
fn drops_the_followers_of_a_commander_gone_offline_released_or_done_walking() {
  let cases: [CommanderEnd; 3] = [
    CommanderEnd {
      name: "offline",
      end: |world, commander| {
        world.objects.take_offline(commander);
      },
    },
    CommanderEnd {
      name: "released",
      end: |world, commander| {
        let _ = world.objects.release(commander);
      },
    },
    CommanderEnd {
      name: "done walking",
      end: |world, commander| {
        // Patrol `lone` ends the walk at its only point.
        assert_eq!(follow(world, commander, "lone"), Ok(()));

        for _ in 0..1_000 {
          if !world.stores.routes.contains(commander) {
            return;
          }

          world.step();
        }
      },
    },
  ];

  for CommanderEnd { name: case, end } in cases {
    let mut world: World = World::new();
    let commander: ObjectId = stalker(&mut world, 4.5);
    let follower: ObjectId = stalker(&mut world, 3.5);
    let squad: ObjectId = create_squad(&mut world.objects, &[commander, follower]);

    assert_eq!(follow(&mut world, squad, "line"), Ok(()));
    world.step();
    assert!(world.find_goal(follower).is_some());

    end(&mut world, commander);
    world.apply_deferred();
    world.step();

    assert!(world.stores.slots.is_empty(), "{case}");
    assert_eq!(world.find_goal(follower), None, "{case}");
  }
}

#[test]
fn drops_a_followers_own_slot_when_it_goes_offline_or_is_released() {
  let mut world: World = World::new();
  let commander: ObjectId = stalker(&mut world, 0.5);
  let offline: ObjectId = stalker(&mut world, 1.5);
  let released: ObjectId = stalker(&mut world, 2.5);
  let kept: ObjectId = stalker(&mut world, 3.5);
  let squad: ObjectId = create_squad(&mut world.objects, &[commander, offline, released, kept]);

  assert_eq!(follow(&mut world, squad, "line"), Ok(()));
  world.step();
  world.objects.take_offline(offline);
  let _ = world.objects.release(released);
  world.apply_deferred();

  assert_eq!(list_slots(&world.stores.slots), [(kept, 2)]);
  assert_eq!(world.find_goal(offline), None);
  assert_eq!(world.find_goal(released), None);
  assert!(world.stores.routes.contains(commander));
}

#[test]
fn moves_the_squads_record_with_its_commander_and_its_followers_behind() {
  let mut world: World = World::new();

  world.move_player(Vec3::new(20.0, 0.0, 10.0));
  let commander: ObjectId = stalker(&mut world, 0.5);
  let follower: ObjectId = stalker(&mut world, -1.0);
  let squad: ObjectId = create_squad(&mut world.objects, &[commander, follower]);

  assert_eq!(follow(&mut world, squad, "line"), Ok(()));

  for _ in 0..500 {
    world.step();

    assert_eq!(world.get_position(squad), world.get_position(commander));
  }

  // Five seconds along `+x` from the line's start, the follower walks behind its commander.
  let commander_at: Vec3 = world.get_position(commander);
  let follower_at: Vec3 = world.get_position(follower);

  assert!(commander_at.x > 4.0, "{commander_at}");
  assert!(follower_at.x < commander_at.x, "{follower_at} behind {commander_at}");
  assert!(
    follower_at.distance(commander_at) < 4.0,
    "{follower_at} near {commander_at}"
  );
  assert_eq!(world.objects.get_level(squad), Some(LEVEL));
}

#[test]
fn ends_a_formation_whose_commander_has_no_route() {
  let mut world: World = World::new();
  let commander: ObjectId = stalker(&mut world, 0.0);
  let follower: ObjectId = stalker(&mut world, -3.0);

  FormationSlots::assign(
    commander,
    &[commander, follower],
    FormationContext {
      config: &world.config,
      stores: &mut world.stores,
      objects: &world.objects,
    },
    world.time.tick,
  );

  assert_eq!(
    list_slots(&world.stores.slots),
    [(follower, 0)],
    "the commander follows no one"
  );

  world.step_formation();

  assert!(world.stores.slots.is_empty());
  assert_eq!(world.find_goal(follower), None);
}
