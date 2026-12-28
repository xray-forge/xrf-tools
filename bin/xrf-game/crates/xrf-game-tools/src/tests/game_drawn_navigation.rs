//! Navigation mesh drawn round the player: filled ground, walls, openings and links.

use std::sync::Arc;

use xrf_game_state::fixtures::fixture_states::navigation_mesh;
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::NavigationMesh;
use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment};

use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_drawn_navigation::GameDrawnNavigation;

/// Returns the segments of the line overlays `width` pixels wide.
fn get_lines(overlays: &[RenderOverlay], width: f32, is_tested: bool) -> Vec<RenderOverlaySegment> {
  overlays
    .iter()
    .filter_map(|overlay| match overlay {
      RenderOverlay::Lines {
        segments,
        width: own,
        is_depth_tested,
      } if *own == width && *is_depth_tested == is_tested => Some(segments.clone()),
      _ => None,
    })
    .flatten()
    .collect()
}

/// Returns the length in metres of the segments of `color`.
fn measure(segments: &[RenderOverlaySegment], color: [f32; 3]) -> f32 {
  segments
    .iter()
    .filter(|segment| segment.colors[0] == color)
    .map(|segment| Vec3::from_array(segment.ends[0]).distance(Vec3::from_array(segment.ends[1])))
    .sum()
}

/// Returns the area in square metres filled in `color`.
fn measure_fill(overlays: &[RenderOverlay], color: [f32; 3]) -> f32 {
  overlays
    .iter()
    .filter_map(|overlay| match overlay {
      RenderOverlay::Triangles {
        triangles, color: own, ..
      } if *own == color => Some(triangles),
      _ => None,
    })
    .flatten()
    .map(|triangle| {
      let [a, b, c] = triangle.map(Vec3::from_array);

      (b - a).cross(c - a).length() / 2.0
    })
    .sum()
}

#[test]
fn fills_the_ground_with_walls_round_it_alone_and_what_is_only_dropped_from_in_red() {
  let mesh: Arc<NavigationMesh> = Arc::new(navigation_mesh());
  let drawn: GameDrawnNavigation = GameDrawnNavigation::new(&mesh, Vec3::new(4.0, 0.0, 4.0));
  let walls: Vec<RenderOverlaySegment> = get_lines(&drawn.overlays, 3.0, true);
  let (floor, roof): ([f32; 3], [f32; 3]) = (GameDrawColors::NAVIGATION_FLOORS[0], GameDrawColors::NAVIGATION_CLOSED);

  assert!((measure_fill(&drawn.overlays, floor) - 64.0).abs() < 0.1);
  assert!((measure_fill(&drawn.overlays, roof) - 32.0).abs() < 0.1);
  // Round the floor of 8 by 8 m and the roof of 4 by 8, and nowhere inside them.
  assert!(
    (measure(&walls, floor) - 32.0).abs() < 0.1,
    "{}",
    measure(&walls, floor)
  );
  assert!((measure(&walls, roof) - 24.0).abs() < 0.1, "{}", measure(&walls, roof));
  assert_eq!(
    get_lines(&drawn.overlays, 3.0, false),
    [RenderOverlaySegment {
      ends: [[4.5, 3.2, -2.5], [3.5, 0.2, -2.5]],
      colors: [GameDrawColors::NAVIGATION_DROP; 2],
    }]
  );
  assert!(drawn.overlays.contains(&RenderOverlay::Points {
    positions: vec![[3.5, 0.2, -2.5]],
    color: GameDrawColors::NAVIGATION_DROP,
    size: 8.0,
    is_depth_tested: false,
  }));
}

#[test]
fn stays_drawn_until_the_player_walks_on_or_the_level_changes() {
  let mesh: Arc<NavigationMesh> = Arc::new(navigation_mesh());
  // The level starts 48 m on, so a few metres back it is out of reach.
  let mut drawn: GameDrawnNavigation = GameDrawnNavigation::new(&mesh, Vec3::new(-48.0, 0.0, 4.0));

  assert!(drawn.is_of(&mesh));
  assert!(!drawn.is_of(&Arc::new(navigation_mesh())));
  drawn.follow(Vec3::new(-52.0, 0.0, 4.0));
  assert!(!drawn.overlays.is_empty());
  drawn.follow(Vec3::new(-54.0, 0.0, 4.0));
  assert!(drawn.overlays.is_empty());
}
