use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_spawn::{Patrol, PatrolLink, PatrolPoint, SpawnPatrolsChunk};

use crate::id::game_vertex_id::GameVertexId;
use crate::patrol::game_patrol::GamePatrol;
use crate::patrol::game_patrol_link::GamePatrolLink;
use crate::patrol::game_patrols::GamePatrols;

fn point(name: &str, x: f32) -> PatrolPoint {
  PatrolPoint {
    name: String::from(name),
    position: Vector3d::new(x, 2.0, 3.0),
    flags: 0,
    level_vertex_id: 40,
    game_vertex_id: 7,
  }
}

#[test]
fn keeps_each_patrols_points_in_order_by_name() {
  let patrols: GamePatrols = GamePatrols::of_spawn(&SpawnPatrolsChunk {
    patrols: vec![Patrol {
      name: String::from("zat_sim_15_spawn"),
      points: vec![point("wp00", 1.0), point("wp01", 5.0)],
      links: Vec::new(),
    }],
  });

  assert_eq!(patrols.len(), 1);
  assert!(patrols.get("absent").is_none());
  assert_eq!(
    patrols.iter().map(|(name, _)| name).collect::<Vec<&str>>(),
    ["zat_sim_15_spawn"]
  );

  let patrol: &GamePatrol = patrols.get("zat_sim_15_spawn").expect("the patrol");

  assert_eq!(patrol.points.len(), 2);
  assert_eq!(patrol.points[0].name, "wp00");
  assert_eq!(patrol.points[0].position, Vec3::new(1.0, 2.0, 3.0));
  assert_eq!(patrol.points[0].level_vertex, Some(40));
  assert_eq!(patrol.points[0].game_vertex, GameVertexId(7));
  assert!(patrol.get_links(0).is_empty() && patrol.get_links(1).is_empty());
}

#[test]
fn names_no_node_for_a_point_off_the_ai_map() {
  let patrol: GamePatrol = GamePatrol::of_spawn(&Patrol {
    name: String::from("off"),
    points: vec![PatrolPoint {
      level_vertex_id: u32::MAX,
      ..point("wp00", 1.0)
    }],
    links: Vec::new(),
  });

  assert_eq!(patrol.points[0].level_vertex, None);
}

#[test]
fn keeps_each_points_links_with_their_weights_and_drops_those_naming_no_point() {
  let patrol: GamePatrol = GamePatrol::of_spawn(&Patrol {
    name: String::from("walk"),
    points: vec![point("wp00", 1.0), point("wp01", 5.0), point("wp02", 9.0)],
    links: vec![
      PatrolLink {
        index: 0,
        links: vec![(1, 1.0), (2, 0.5), (3, 1.0)],
      },
      PatrolLink {
        index: 2,
        links: vec![(0, 1.0)],
      },
      PatrolLink {
        index: 5,
        links: vec![(0, 1.0)],
      },
    ],
  });

  assert_eq!(
    patrol.get_links(0),
    [
      GamePatrolLink { to: 1, weight: 1.0 },
      GamePatrolLink { to: 2, weight: 0.5 }
    ]
  );
  assert!(patrol.get_links(1).is_empty(), "a dead end");
  assert_eq!(patrol.get_links(2), [GamePatrolLink { to: 0, weight: 1.0 }]);
  assert!(patrol.get_links(5).is_empty());
  assert_eq!(patrol.links.len(), patrol.points.len());
}
