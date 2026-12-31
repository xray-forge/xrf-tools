//! Overlay shapes per kind, in renderer space and by colour.

use xrf_game_objects::ObjectId;
use xrf_game_server::{GameCreaturePath, GameCreaturePathState};
use xrf_game_state::{GameProjectile, GameProjectileStage};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment};

use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_draw_overlays::GameDrawOverlays;
use crate::read::draw::game_draw_body::GameDrawBody;
use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;

#[test]
fn draws_a_squad_line_to_its_smart_terrain_in_renderer_space() {
  let overlays: Vec<RenderOverlay> = GameDrawOverlays::draw_squads(&[
    GameDrawSquad {
      position: Vec3::new(5.0, 0.0, 5.0),
      is_online: true,
      smart: Some(Vec3::new(40.0, 1.0, 40.0)),
    },
    GameDrawSquad {
      position: Vec3::new(-5.0, 0.0, 8.0),
      is_online: false,
      smart: None,
    },
  ]);

  assert_eq!(
    overlays,
    [
      RenderOverlay::Lines {
        segments: vec![RenderOverlaySegment {
          ends: [[5.0, 0.0, -5.0], [40.0, 1.0, -40.0]],
          colors: [GameDrawColors::SQUAD_ONLINE, GameDrawColors::SMART],
        }],
        width: 2.0,
        is_depth_tested: false,
      },
      RenderOverlay::Points {
        positions: vec![[5.0, 0.0, -5.0]],
        color: GameDrawColors::SQUAD_ONLINE,
        size: 10.0,
        is_depth_tested: false,
      },
      RenderOverlay::Points {
        positions: vec![[-5.0, 0.0, -8.0]],
        color: GameDrawColors::SQUAD_OFFLINE,
        size: 10.0,
        is_depth_tested: false,
      },
    ]
  );
}

#[test]
fn rings_the_actor_at_the_online_and_offline_distances() {
  let actor: Vec3 = Vec3::new(10.0, 2.0, 30.0);
  let overlays: Vec<RenderOverlay> = GameDrawOverlays::draw_switch(&GameDrawSwitch {
    actor,
    online_distance: 100.0,
    offline_distance: 150.0,
    online: vec![Vec3::new(1.0, 0.0, 1.0)],
    offline: Vec::new(),
  });
  let RenderOverlay::Lines {
    segments,
    is_depth_tested: false,
    ..
  } = &overlays[0]
  else {
    panic!("the rings first, through what stands in front, not {:?}", overlays[0]);
  };
  let mirrored: Vec3 = Vec3::new(10.0, 2.0, -30.0);
  let radii = |color: [f32; 3]| -> Vec<f32> {
    segments
      .iter()
      .filter(|segment| segment.colors[0] == color)
      .flat_map(|segment| segment.ends)
      .map(|end| Vec3::from_array(end).distance(mirrored))
      .collect()
  };

  for (color, radius) in [(GameDrawColors::ONLINE, 100.0), (GameDrawColors::OFFLINE_RING, 150.0)] {
    let found: Vec<f32> = radii(color);

    assert!(!found.is_empty());
    assert!(found.iter().all(|found| (found - radius).abs() < 1e-3), "{found:?}");
  }

  // One online object in green, and no grey discs.
  assert_eq!(overlays.len(), 2);
  assert!(matches!(&overlays[1], RenderOverlay::Points { color, .. } if *color == GameDrawColors::ONLINE));
}

fn walker(id: u32, x: f32, state: GameCreaturePathState) -> GameCreaturePath {
  let (from, goal): (Vec3, Vec3) = (Vec3::new(x, 0.0, 0.0), Vec3::new(x, 0.0, 4.0));

  GameCreaturePath {
    id: ObjectId::of_index(id),
    name: format!("walker_{id}"),
    distance_m: x,
    source: Some("patrol"),
    state,
    speed_m_per_s: 1.0,
    asked_speed_m_per_s: 1.0,
    left_m: Some(4.0),
    blocked_ticks: None,
    gives_way_to: None,
    beside: None,
    position_m: from.to_array(),
    goal_m: goal.to_array(),
    radius_m: 0.35,
    way: vec![from, goal],
  }
}

#[test]
fn draws_each_way_by_how_its_creature_gets_on_and_a_line_to_whom_it_makes_way_for() {
  let giving: GameCreaturePath = GameCreaturePath {
    gives_way_to: Some(ObjectId::of_index(2).get_raw()),
    ..walker(1, 1.0, GameCreaturePathState::Walking)
  };
  let overlays: Vec<RenderOverlay> = GameDrawOverlays::draw_paths(&[
    giving,
    walker(2, 2.0, GameCreaturePathState::Blocked),
    walker(3, 3.0, GameCreaturePathState::Walking),
    walker(4, 4.0, GameCreaturePathState::Arrived),
  ]);
  let RenderOverlay::Lines { segments, .. } = &overlays[0] else {
    panic!("the lines first, not {:?}", overlays[0]);
  };
  // The path is 4 m long and a ring's segment far shorter.
  let ways: Vec<[f32; 3]> = segments
    .iter()
    .filter(|segment| Vec3::from_array(segment.ends[0]).distance(Vec3::from_array(segment.ends[1])) > 3.0)
    .map(|segment| segment.colors[0])
    .collect();

  assert_eq!(
    ways,
    [
      GameDrawColors::PATH_GIVING_WAY,
      GameDrawColors::PATH_BLOCKED,
      GameDrawColors::PATH
    ],
    "none for the one that arrived"
  );
  assert!(
    segments
      .iter()
      .any(|segment| segment.colors == [GameDrawColors::PATH_GIVING_WAY, GameDrawColors::PATH_BLOCKED])
  );
  assert_eq!(overlays.len(), 4, "a goal disc a colour");
}

fn projectile(id: u32, x: f32, stage: GameProjectileStage) -> GameProjectile {
  GameProjectile {
    id: ObjectId::of_index(id),
    owner: ObjectId::of_index(0),
    weapon: None,
    position: Vec3::new(x, 1.0, 2.0),
    velocity: Vec3::Z * 8.0,
    stage,
    fuse_left: None,
    is_ended_by_contact: true,
    burn_left: None,
    detonation_power: None,
  }
}

#[test]
fn draws_a_falling_item_with_a_line_to_where_it_falls() {
  let overlays: Vec<RenderOverlay> = GameDrawOverlays::draw_bodies(&[GameDrawBody {
    position: Vec3::new(5.0, 3.0, 2.0),
    velocity: Vec3::NEG_Y * 4.0,
  }]);

  let RenderOverlay::Lines { segments, .. } = &overlays[0] else {
    panic!("lines first: {overlays:?}");
  };

  assert_eq!(segments[0].ends, [[5.0, 3.0, -2.0], [5.0, 2.0, -2.0]]);
  assert_eq!(overlays.len(), 2, "and a disc");
  assert!(GameDrawOverlays::draw_bodies(&[]).is_empty());
}

#[test]
fn draws_a_projectile_with_a_line_to_where_it_flies_and_a_lying_one_without() {
  let overlays: Vec<RenderOverlay> = GameDrawOverlays::draw_projectiles(&[
    projectile(1, 5.0, GameProjectileStage::Flying),
    projectile(2, 6.0, GameProjectileStage::Resting),
  ]);

  let RenderOverlay::Lines { segments, .. } = &overlays[0] else {
    panic!("lines first: {overlays:?}");
  };

  assert_eq!(segments.len(), 1);
  assert_eq!(segments[0].ends, [[5.0, 1.0, -2.0], [5.0, 1.0, -4.0]]);
  assert_eq!(overlays.len(), 3, "a disc of each stage");
}
