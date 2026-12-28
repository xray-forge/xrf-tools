use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment};

use crate::scene::level::page::level_overlays::LevelOverlays;
use crate::tests::support::test_context::create_test_context;

fn segments(count: usize) -> Vec<RenderOverlaySegment> {
  vec![
    RenderOverlaySegment {
      ends: [[0.0; 3]; 2],
      colors: [[1.0; 3]; 2],
    };
    count
  ]
}

#[test]
fn packs_segments_triangles_and_the_sun() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let overlays: LevelOverlays = LevelOverlays::new(
    &context.device,
    &[
      RenderOverlay::Lines {
        segments: segments(1),
        width: 2.0,
        is_depth_tested: true,
      },
      RenderOverlay::Lines {
        segments: segments(2),
        width: 1.0,
        is_depth_tested: false,
      },
      RenderOverlay::Triangles {
        triangles: vec![[[0.0; 3]; 3]; 2],
        color: [0.0, 1.0, 0.0],
        opacity: 0.5,
      },
      RenderOverlay::Sun {
        color: [1.0, 0.9, 0.8],
        size: 24.0,
      },
    ],
    5,
  );

  assert_eq!(overlays.version, 5);
  assert_eq!(overlays.lines.as_ref().map(|(_, count)| *count), Some(3));
  assert_eq!(overlays.triangles.as_ref().map(|(_, count)| *count), Some(6));
  assert!(overlays.sun.is_some());

  let empty: LevelOverlays = LevelOverlays::new(
    &context.device,
    &[RenderOverlay::Lines {
      segments: segments(0),
      width: 1.0,
      is_depth_tested: true,
    }],
    6,
  );

  assert!(empty.triangles.is_none());
  assert!(empty.lines.is_none());
  assert!(empty.sun.is_none());
}
