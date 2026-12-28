use xray_spawn::ClsId;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::crowd::crowd_body::CrowdBody;
use crate::crowd::crowd_stance::CrowdStance;
use crate::tests::fixtures::{LEVEL, World, create, create_field, walk_to};

fn dog(world: &mut World, position: Vec3) -> ObjectId {
  create(&mut world.objects, "dog", ClsId::SmDogS, position, *LEVEL)
}

#[test]
fn finds_those_within_reach_whatever_cell_they_stand_in() {
  let mut world: World = World::new();
  let near: [ObjectId; 3] = [
    dog(&mut world, Vec3::new(5.9, 0.0, 5.9)),
    dog(&mut world, Vec3::new(6.1, 0.0, 6.1)),
    dog(&mut world, Vec3::new(9.0, 0.0, 6.0)),
  ];

  dog(&mut world, Vec3::new(9.1, 0.0, 6.0));
  dog(&mut world, Vec3::new(6.0, 5.0, 6.0));
  dog(&mut world, Vec3::new(-6.0, 0.0, -6.0));
  world.gather();

  let mut found: Vec<ObjectId> = world
    .crowd
    .find_near(Vec3::new(6.0, 0.0, 6.0), 3.0)
    .map(|body| body.id)
    .collect();

  found.sort_unstable();
  assert_eq!(found, near);
  assert_eq!(world.crowd.find_near(Vec3::new(40.0, 0.0, 6.0), 3.0).count(), 0);
}

#[test]
fn tells_who_keeps_the_way_by_what_each_does_then_by_id() {
  let mut world: World = World::new();
  let standing: ObjectId = dog(&mut world, Vec3::new(1.0, 0.0, 1.0));
  let first: ObjectId = dog(&mut world, Vec3::new(3.0, 0.0, 1.0));
  let second: ObjectId = dog(&mut world, Vec3::new(5.0, 0.0, 1.0));

  for id in [first, second] {
    world.send(id, walk_to(Vec3::new(9.0, 0.0, 9.0), 1.0));
  }

  world.gather();

  let body = |id: ObjectId| -> &CrowdBody { world.crowd.get(id).expect("a body") };

  assert_eq!(body(world.player).stance, CrowdStance::Player);
  assert_eq!(body(standing).stance, CrowdStance::Standing);
  assert_eq!(body(second).stance, CrowdStance::Walking);
  assert!(body(world.player).keeps_way(body(standing)));
  assert!(body(standing).keeps_way(body(first)));
  assert!(body(first).keeps_way(body(second)) && !body(second).keeps_way(body(first)));
}

#[test]
fn finds_those_beside_a_body_by_how_wide_each_is() {
  let mut world: World = World::new();
  let giant: ObjectId = create(
    &mut world.objects,
    "giant",
    ClsId::SmGiant,
    Vec3::new(8.0, 0.0, 5.0),
    *LEVEL,
  );

  dog(&mut world, Vec3::new(5.0, 0.0, 8.0));
  world.gather();

  let radius: f32 = world.crowd.get(giant).expect("a body").radius;
  let side: f32 = 3.0 - radius;
  let find = |gap: f32| -> Vec<ObjectId> {
    world
      .crowd
      .find_beside(Vec3::new(5.0, 0.0, 5.0), 0.5, gap)
      .map(|body| body.id)
      .collect()
  };

  assert!(radius > 0.35, "wider than the dog: {radius} m");
  assert_eq!(find(side - 0.49), [giant], "the dog, as far off, is not as wide");
  assert!(find(side - 0.51).is_empty());
}

/// Counts the bodies measured as each of `count` dogs, 3 m apart, looks for others within 6 m.
fn count_candidates(count: u16) -> usize {
  let side: u16 = count.isqrt();
  let mut world: World = World::on(create_field(
    Vec3::ZERO,
    u32::from(side) * 3,
    u32::from(side) * 3,
    |_, _| Some(0.0),
  ));

  for index in 0..count {
    let (column, row): (f32, f32) = (f32::from(index / side), f32::from(index % side));

    dog(&mut world, Vec3::new(column * 3.0, 0.0, row * 3.0));
  }

  world.gather();
  world
    .objects
    .get_creatures()
    .iter()
    .map(|(id, _)| world.crowd.find_candidates(world.get_position(id), 6.0).count())
    .sum()
}

#[test]
fn measures_only_bodies_near_each_other_however_large_the_crowd() {
  let (few, many): (usize, usize) = (count_candidates(100), count_candidates(400));

  assert!(few <= 100 * 40, "{few} by 100");
  // Four times as many, and fewer of them at the edge.
  assert!(many <= few * 5, "{many} by 400 after {few} by 100");
}
