//! Overlay shapes per kind as the renderer draws them: positions mirrored into renderer space and colours by kind.

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment};

use crate::tools::draw::game_draw_colors::GameDrawColors;
use crate::tools::draw::game_draw_overlays::GameDrawOverlays;
use crate::tools::read::draw::game_draw_squad::GameDrawSquad;
use crate::tools::read::draw::game_draw_switch::GameDrawSwitch;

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

  // The online object, green; no grey points where none is offline.
  assert_eq!(overlays.len(), 2);
  assert!(matches!(&overlays[1], RenderOverlay::Points { color, .. } if *color == GameDrawColors::ONLINE));
}
