use xrf_math::glam::Vec3;

use crate::graph::level_id::LevelId;
use crate::patrol::game_patrol::GamePatrol;
use crate::patrol::game_patrol_builder::GamePatrolBuilder;
use crate::patrol::game_patrol_link::GamePatrolLink;
use crate::patrol::game_patrol_point::GamePatrolPoint;
use crate::patrol::game_patrols::GamePatrols;

fn point(x: f32) -> GamePatrolPoint {
  GamePatrolPoint {
    position: Vec3::new(x, 0.0, 0.0),
    name: None,
    flags: 0,
  }
}

fn level() -> LevelId {
  LevelId::new(1, "shore")
}

fn link(to: u32, weight: f32) -> GamePatrolLink {
  GamePatrolLink { to, weight }
}

/// Creates a builder of three points a metre apart with `links`, each with the point it leaves.
fn builder(links: &[(u32, GamePatrolLink)]) -> GamePatrolBuilder {
  let mut builder: GamePatrolBuilder = GamePatrolBuilder::new(level());

  for index in 0..3_u8 {
    builder.add_point(point(f32::from(index)));
  }

  for (from, link) in links {
    builder.add_link(*from, *link);
  }

  builder
}

fn refuse(patrol: GamePatrolBuilder) -> String {
  GamePatrols::default()
    .add(String::from("walk"), patrol)
    .expect_err("refused")
    .to_string()
}

#[test]
fn groups_links_by_point_in_the_order_added() {
  let mut patrols: GamePatrols = GamePatrols::default();

  patrols
    .add(
      String::from("walk"),
      builder(&[(2, link(0, 1.0)), (0, link(2, 0.5)), (0, link(1, 1.0))]),
    )
    .expect("the patrol builds");

  let patrol: &GamePatrol = patrols.get("walk").expect("the patrol by its name");

  assert_eq!(patrol.get_level(), level());
  assert_eq!(patrol.get_points().len(), 3);
  assert_eq!(patrol.get_point(1), Some(&point(1.0)));
  assert_eq!(patrol.get_point(3), None);
  assert_eq!(patrol.get_links(0), [link(2, 0.5), link(1, 1.0)]);
  assert!(patrol.get_links(1).is_empty(), "a dead end");
  assert_eq!(patrol.get_links(2), [link(0, 1.0)]);
  assert!(patrol.get_links(3).is_empty(), "a point the patrol lacks");
}

#[test]
fn refuses_a_second_patrol_of_one_name_and_keeps_the_first() {
  let mut patrols: GamePatrols = GamePatrols::default();

  patrols
    .add(String::from("walk"), builder(&[]))
    .expect("the patrol builds");

  let error: String = patrols
    .add(String::from("walk"), GamePatrolBuilder::new(level()))
    .expect_err("refused")
    .to_string();

  assert!(error.contains("Two patrols are called 'walk'"), "{error}");
  assert_eq!(patrols.len(), 1);
  assert_eq!(patrols.get("walk").map(|patrol| patrol.get_points().len()), Some(3));
}

#[test]
fn refuses_a_link_from_or_to_a_point_the_patrol_lacks() {
  for (from, to) in [(0, 3), (3, 0)] {
    let error: String = refuse(builder(&[(from, link(to, 1.0))]));

    assert!(
      error.contains(&format!("'walk' links point {from} to {to}, but has 3 points")),
      "{error}"
    );
  }
}

#[test]
fn refuses_a_weight_no_choice_can_be_drawn_by_and_a_point_at_no_finite_place() {
  for weight in [-1.0, f32::NAN, f32::INFINITY] {
    assert!(refuse(builder(&[(0, link(1, weight))])).contains("links point 0 to 1 with weight"));
  }

  let mut patrol: GamePatrolBuilder = builder(&[]);

  patrol.add_point(point(f32::NAN));

  assert!(refuse(patrol).contains("'walk' has point 3 at no finite place"));
}
