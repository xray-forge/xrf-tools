use xray_spawn::ClsId;
use xrf_game_objects::ObjectId;
use xrf_math::glam::{Vec2, Vec3};
use xrf_navigation_mesh::NavigationMesh;
use xrf_navigation_mesh::fixtures::FloorPlan;

use crate::give_way::give_way::GiveWay;
use crate::give_way::give_way_stats::GiveWayStats;
use crate::goal::move_goal::MoveGoal;
use crate::goal::move_source::MoveSource;
use crate::goal::move_status::MoveStatus;
use crate::planning::path_request::PathRequest;
use crate::tests::fixtures::{LEVEL, World, create, create_field, draw_ground, walk_to};

/// The radii of two dogs less the skin they may press in by.
const APART: f32 = 0.65;

fn create_rooms() -> World {
  World::on(create_field(Vec3::ZERO, 23, 11, |column, row| {
    (!(10..13).contains(&column) || row == 5).then_some(0.0)
  }))
}

fn dog(world: &mut World, position: Vec3) -> ObjectId {
  create(&mut world.objects, "dog", ClsId::SmDogS, position, *LEVEL)
}

fn walk(world: &mut World, walkers: &[(ObjectId, MoveGoal)], ids: &[ObjectId], ticks: usize) -> f32 {
  let mut closest: f32 = f32::INFINITY;

  for _ in 0..ticks {
    world.step_sent(walkers);

    for (index, id) in ids.iter().enumerate() {
      for other in &ids[..index] {
        closest = closest.min(world.get_position(*id).distance(world.get_position(*other)));
      }
    }
  }

  closest
}

fn get_status(world: &World, id: ObjectId, goal: &MoveGoal) -> Option<MoveStatus> {
  world.stores.get_status(id, goal)
}

#[test]
fn walks_through_a_door_another_stands_in_who_steps_aside() {
  let mut world: World = create_rooms();
  let door: Vec3 = Vec3::new(11.0, 0.0, 5.0);
  let walker: ObjectId = dog(&mut world, Vec3::new(6.0, 0.0, 5.0));
  let standing: ObjectId = dog(&mut world, door);
  let goal: MoveGoal = walk_to(Vec3::new(18.0, 0.0, 5.0), 1.5);

  world.move_player(Vec3::new(1.0, 0.0, 1.0));

  let closest: f32 = walk(&mut world, &[(walker, goal)], &[walker, standing], 3000);

  assert_eq!(get_status(&world, walker, &goal), Some(MoveStatus::Reached));
  assert!(closest >= APART, "{closest} m apart");
  assert!(world.get_position(standing).distance(door) > 0.7, "it stood aside");
  assert!(world.stores.give_ways.is_empty(), "nobody is in its way any more");
}

#[test]
fn asks_the_player_nothing() {
  let mut world: World = create_rooms();
  let door: Vec3 = Vec3::new(11.0, 0.0, 5.0);
  let walker: ObjectId = dog(&mut world, Vec3::new(6.0, 0.0, 5.0));
  let goal: MoveGoal = walk_to(Vec3::new(18.0, 0.0, 5.0), 1.5);

  world.move_player(door);
  walk(&mut world, &[(walker, goal)], &[], 1500);

  assert!(world.stores.give_ways.is_empty());
  assert_eq!(get_status(&world, walker, &goal), Some(MoveStatus::Moving));
  assert!(world.get_position(walker).x < door.x);
}

#[test]
fn lets_two_meeting_in_a_passage_both_through() {
  let mut world: World = create_rooms();
  let one: ObjectId = dog(&mut world, Vec3::new(6.0, 0.0, 5.0));
  let other: ObjectId = dog(&mut world, Vec3::new(16.0, 0.0, 5.0));
  let goals: [(ObjectId, MoveGoal); 2] = [
    (one, walk_to(Vec3::new(18.0, 0.0, 3.0), 1.5)),
    (other, walk_to(Vec3::new(4.0, 0.0, 7.0), 1.5)),
  ];

  world.move_player(Vec3::new(1.0, 0.0, 1.0));

  let closest: f32 = walk(&mut world, &goals, &[one, other], 3000);

  for (id, goal) in goals {
    assert_eq!(get_status(&world, id, &goal), Some(MoveStatus::Reached));
  }

  assert!(closest >= APART, "{closest} m apart");
}

#[test]
fn turns_off_before_somebody_standing_past_its_turn() {
  let mut world: World = World::on(draw_ground(&[
    ".......", //
    "####.##", "####.##", "####.##", "####.##",
  ]));
  let walker: ObjectId = dog(&mut world, Vec3::new(0.0, 0.0, 0.0));
  let goal: MoveGoal = walk_to(Vec3::new(4.0, 0.0, 4.0), 3.5);

  world.move_player(Vec3::new(4.8, 0.0, 0.0));
  walk(&mut world, &[(walker, goal)], &[], 600);

  assert_eq!(get_status(&world, walker, &goal), Some(MoveStatus::Reached));
}

#[test]
fn presses_into_nobody_it_walks_straight_at() {
  // A passage of cells 0.7 m wide, as wide as the two bodies.
  let (_, mesh) = FloorPlan::new(24, 1, |_, _| Some(0.0)).place(Vec2::ZERO, 0.7).build();
  let mut world: World = World::on(mesh);
  let [west, east]: [Vec3; 2] = [Vec3::new(1.0, 0.0, 0.35), Vec3::new(15.0, 0.0, 0.35)];
  let ids: [ObjectId; 2] =
    [west, east].map(|position| create(&mut world.objects, "stalker", ClsId::AiStlS, position, *LEVEL));

  world.move_player(Vec3::new(50.0, 0.0, 50.0));

  let closest: f32 = walk(
    &mut world,
    &[(ids[0], walk_to(east, 1.5)), (ids[1], walk_to(west, 1.5))],
    &ids,
    1500,
  );

  assert!((0.699..0.75).contains(&closest), "{closest} m apart");
}

#[test]
fn goes_back_to_its_walk_once_the_way_is_clear() {
  let mut world: World = create_rooms();
  let post: MoveGoal = walk_to(Vec3::new(11.0, 0.0, 5.0), 1.5);
  let guard: ObjectId = dog(&mut world, post.position);
  let walker: ObjectId = dog(&mut world, Vec3::new(6.0, 0.0, 5.0));
  let goal: MoveGoal = walk_to(Vec3::new(18.0, 0.0, 5.0), 1.5);

  world.move_player(Vec3::new(1.0, 0.0, 1.0));
  walk(&mut world, &[(guard, post), (walker, goal)], &[], 3000);

  assert_eq!(get_status(&world, walker, &goal), Some(MoveStatus::Reached));
  assert_eq!(get_status(&world, guard, &post), Some(MoveStatus::Reached));
  assert!(world.get_position(guard).distance(post.position) <= MoveGoal::ACCEPTANCE_RADIUS);
}

#[test]
fn lands_on_nobody_under_a_ledge() {
  // A ledge three metres up along `x`, over ground that goes on below it.
  let mesh: NavigationMesh = create_field(Vec3::ZERO, 12, 5, |column, _| Some(if column < 6 { 3.0 } else { 0.0 }));
  let mut world: World = World::on(mesh);
  let under: ObjectId = dog(&mut world, Vec3::new(6.0, 0.0, 2.0));
  let walker: ObjectId = dog(&mut world, Vec3::new(2.0, 3.0, 2.0));
  let goal: MoveGoal = walk_to(Vec3::new(10.0, 0.0, 2.0), 1.5);

  world.move_player(Vec3::new(11.0, 0.0, 4.0));

  let closest: f32 = walk(&mut world, &[(walker, goal)], &[under, walker], 2000);

  assert_eq!(get_status(&world, walker, &goal), Some(MoveStatus::Reached));
  assert!(closest >= APART, "{closest} m apart");
}

#[test]
fn searches_round_one_standing_in_the_nearer_of_two_doors() {
  let mesh: NavigationMesh = create_field(Vec3::ZERO, 21, 13, |column, row| {
    (column != 10 || row == 4 || row == 8).then_some(0.0)
  });
  let mut world: World = World::on(mesh);
  let walker: ObjectId = dog(&mut world, Vec3::new(4.0, 0.0, 4.6));
  let goal: MoveGoal = walk_to(Vec3::new(16.0, 0.0, 5.4), 1.5);

  world.move_player(Vec3::new(10.0, 0.0, 4.0));
  world.gather();
  world.plan(&[PathRequest {
    id: walker,
    source: MoveSource::Patrol,
    goal,
  }]);
  walk(&mut world, &[(walker, goal)], &[], 2000);

  assert_eq!(
    get_status(&world, walker, &goal),
    Some(MoveStatus::Reached),
    "past the player, who never moves"
  );
}

#[test]
fn backs_off_to_another_place_where_its_own_lies_past_one_with_no_room() {
  let mut world: World = World::on(create_field(Vec3::ZERO, 16, 11, |column, row| {
    (column <= 10 || row == 5).then_some(0.0)
  }));
  let [entering, leaving]: [ObjectId; 2] = [12.0, 14.0].map(|x| {
    create(
      &mut world.objects,
      "giant",
      ClsId::SmGiant,
      Vec3::new(x, 0.0, 5.0),
      *LEVEL,
    )
  });
  let goal: MoveGoal = walk_to(Vec3::new(2.0, 0.0, 5.0), 1.5);

  world.move_player(Vec3::new(1.0, 0.0, 1.0));
  // The giant bars the only way out of the dead end, where two giants cannot pass each other.
  world.stores.give_ways.insert(
    entering,
    GiveWay {
      goal: walk_to(Vec3::new(15.0, 0.0, 5.0), 1.5),
      until: 3000,
      rank: entering,
    },
    world.time.tick,
  );
  walk(&mut world, &[(leaving, goal)], &[], 2500);

  assert_eq!(get_status(&world, leaving, &goal), Some(MoveStatus::Reached));
}

/// Sums the searches for room of `count` dogs that each walk through a door another stands in.
fn sum_doors(count: u16) -> GiveWayStats {
  let mut world: World = World::on(create_field(Vec3::ZERO, 23, u32::from(count) * 12, |column, row| {
    (row % 12 != 11 && (!(10..13).contains(&column) || row % 12 == 5)).then_some(0.0)
  }));
  let walkers: Vec<(ObjectId, MoveGoal)> = (0..count)
    .map(|index| {
      let along: f32 = f32::from(index * 12 + 5);
      let goal: MoveGoal = walk_to(Vec3::new(18.0, 0.0, along), 1.5);

      dog(&mut world, Vec3::new(11.0, 0.0, along));

      (dog(&mut world, Vec3::new(6.0, 0.0, along)), goal)
    })
    .collect();
  let mut sum: GiveWayStats = GiveWayStats::default();

  world.move_player(Vec3::new(1.0, 0.0, 1.0));

  for _ in 0..2_000 {
    world.step_sent(&walkers);
    sum.blocked += world.give_way_stats.blocked;
    sum.visited += world.give_way_stats.visited;
    sum.waiting += world.give_way_stats.waiting;
  }

  for (id, goal) in &walkers {
    assert_eq!(get_status(&world, *id, goal), Some(MoveStatus::Reached));
  }

  sum
}

#[test]
fn searches_as_much_room_at_each_door_however_many_are_blocked() {
  let (few, many): (GiveWayStats, GiveWayStats) = (sum_doors(2), sum_doors(8));

  assert!((2..=2 * 4).contains(&few.blocked), "{few:?}");
  assert!((2..=2 * 15).contains(&few.visited), "{few:?}");
  // Four times as many doors.
  assert!(many.blocked <= few.blocked * 5, "{many:?} after {few:?}");
  assert!(many.visited <= few.visited * 5, "{many:?} after {few:?}");
  assert_eq!(many.waiting, 0);
}
