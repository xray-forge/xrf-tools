use crate::overlay::render_overlay::RenderOverlay;
use crate::overlay::render_overlay_segment::RenderOverlaySegment;

#[test]
fn reads_overlays_as_the_viewers_send_them() {
  let overlays: Vec<RenderOverlay> = serde_json::from_str(
    r#"[{"kind":"lines","segments":[{"ends":[[0,0,0],[1,0,0]],"colors":[[1,0,0],[1,0,0]]}],"width":2,"isDepthTested":false},{"kind":"points","positions":[[0,1,0]],"color":[1,1,1],"size":8,"isDepthTested":false},{"kind":"triangles","triangles":[[[0,0,0],[1,0,0],[0,0,1]]],"color":[0,1,0],"opacity":0.5},{"kind":"sun","color":[1,1,1],"size":24}]"#,
  )
  .unwrap();

  assert_eq!(
    overlays,
    vec![
      RenderOverlay::Lines {
        segments: vec![RenderOverlaySegment {
          ends: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
          colors: [[1.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
        }],
        width: 2.0,
        is_depth_tested: false,
      },
      RenderOverlay::Points {
        positions: vec![[0.0, 1.0, 0.0]],
        color: [1.0, 1.0, 1.0],
        size: 8.0,
        is_depth_tested: false,
      },
      RenderOverlay::Triangles {
        triangles: vec![[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]],
        color: [0.0, 1.0, 0.0],
        opacity: 0.5,
      },
      RenderOverlay::Sun {
        color: [1.0, 1.0, 1.0],
        size: 24.0,
      },
    ]
  );
}

#[test]
fn refuses_a_partial_segment_or_point() {
  assert!(
    serde_json::from_str::<RenderOverlay>(
      r#"{"kind":"lines","segments":[{"ends":[[0,0,0]],"colors":[[1,0,0],[1,0,0]]}],"width":1,"isDepthTested":false}"#
    )
    .is_err()
  );
  assert!(
    serde_json::from_str::<RenderOverlay>(
      r#"{"kind":"points","positions":[[0,1]],"color":[1,1,1],"size":8,"isDepthTested":false}"#
    )
    .is_err()
  );
}
