use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::give_way::give_way::GiveWay;
use crate::goal::move_goal::MoveGoal;
use crate::goal::move_source::MoveSource;
use crate::goal::move_status::MoveStatus;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::planning::path_request::PathRequest;
use crate::tests::fixtures::{LEVEL, World, create, create_field, goal_on};

/// Distance two dogs keep: their radii less the skin they may press in by.
const APART: f32 = 0.65;

/// Creates two rooms ten metres a side that only the gap at `z` 5 joins, one cell wide and three long.
fn create_rooms() -> World {
  World::on(create_field(Vec3::ZERO, 23, 11, |column, row| {
    (!(10..13).contains(&column) || row == 5).then_some(0)
  }))
}

fn dog(world: &mut World, position: Vec3) -> ObjectId {
  create(&mut world.objects, "dog", ClsId::SmDogS, position, LEVEL)
}

/// Steps `world` `ticks` times with each of `walkers` sent to its goal, and returns the closest any two of `ids` came.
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
  let goal: MoveGoal = goal_on(&world.grid, Vec3::new(18.0, 0.0, 5.0), 1.5);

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
  let goal: MoveGoal = goal_on(&world.grid, Vec3::new(18.0, 0.0, 5.0), 1.5);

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
    (one, goal_on(&world.grid, Vec3::new(18.0, 0.0, 3.0), 1.5)),
    (other, goal_on(&world.grid, Vec3::new(4.0, 0.0, 7.0), 1.5)),
  ];

  world.move_player(Vec3::new(1.0, 0.0, 1.0));

  let closest: f32 = walk(&mut world, &goals, &[one, other], 3000);

  for (id, goal) in goals {
    assert_eq!(get_status(&world, id, &goal), Some(MoveStatus::Reached));
  }

  assert!(closest >= APART, "{closest} m apart");
}

#[test]
fn goes_back_to_its_goal_once_the_way_is_clear() {
  let mut world: World = create_rooms();
  let post: MoveGoal = goal_on(&world.grid, Vec3::new(11.0, 0.0, 5.0), 1.5);
  let guard: ObjectId = dog(&mut world, post.position);
  let walker: ObjectId = dog(&mut world, Vec3::new(6.0, 0.0, 5.0));
  let goal: MoveGoal = goal_on(&world.grid, Vec3::new(18.0, 0.0, 5.0), 1.5);

  world.move_player(Vec3::new(1.0, 0.0, 1.0));
  walk(&mut world, &[(guard, post), (walker, goal)], &[], 3000);

  assert_eq!(get_status(&world, walker, &goal), Some(MoveStatus::Reached));
  assert_eq!(get_status(&world, guard, &post), Some(MoveStatus::Reached));
  assert!(world.get_position(guard).distance(post.position) <= MoveGoal::ACCEPTANCE_RADIUS);
}

#[test]
fn lands_on_nobody_under_a_ledge() {
  // A ledge three metres up along `x`, which the ground under it goes on from.
  let grid: NavigationGrid = create_field(Vec3::ZERO, 12, 5, |column, _| Some(if column < 6 { 3_000 } else { 0 }));
  let mut world: World = World::on(grid);
  let under: ObjectId = dog(&mut world, Vec3::new(6.0, 0.0, 2.0));
  let walker: ObjectId = dog(&mut world, Vec3::new(2.0, 3.0, 2.0));
  let goal: MoveGoal = goal_on(&world.grid, Vec3::new(10.0, 0.0, 2.0), 1.5);

  world.move_player(Vec3::new(11.0, 0.0, 4.0));

  let closest: f32 = walk(&mut world, &[(walker, goal)], &[under, walker], 2000);

  assert_eq!(get_status(&world, walker, &goal), Some(MoveStatus::Reached));
  assert!(closest >= APART, "{closest} m apart");
}

#[test]
fn searches_round_one_standing_in_the_nearer_of_two_doors() {
  // Two gaps in a wall, one straight ahead and one four metres aside.
  let grid: NavigationGrid = create_field(Vec3::ZERO, 21, 13, |column, row| {
    (column != 10 || row == 4 || row == 8).then_some(0)
  });
  let mut world: World = World::on(grid);
  let walker: ObjectId = dog(&mut world, Vec3::new(4.0, 0.0, 4.6));
  let goal: MoveGoal = goal_on(&world.grid, Vec3::new(16.0, 0.0, 5.4), 1.5);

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
  // A room with a dead end one cell wide off it, five metres long.
  let mut world: World = World::on(create_field(Vec3::ZERO, 16, 11, |column, row| {
    (column <= 10 || row == 5).then_some(0)
  }));
  let [entering, leaving]: [ObjectId; 2] = [12.0, 14.0].map(|x| {
    create(
      &mut world.objects,
      "giant",
      ClsId::SmGiant,
      Vec3::new(x, 0.0, 5.0),
      LEVEL,
    )
  });
  let goal: MoveGoal = goal_on(&world.grid, Vec3::new(2.0, 0.0, 5.0), 1.5);

  world.move_player(Vec3::new(1.0, 0.0, 1.0));
  // It stands off somebody's way down the dead end, whose only way out it bars: two giants do not get past each other
  // there.
  world.stores.give_ways.insert(
    entering,
    GiveWay {
      goal: goal_on(&world.grid, Vec3::new(15.0, 0.0, 5.0), 1.5),
      until: 3000,
      rank: entering,
    },
    world.time.tick,
  );
  walk(&mut world, &[(leaving, goal)], &[], 2500);

  assert_eq!(get_status(&world, leaving, &goal), Some(MoveStatus::Reached));
}
