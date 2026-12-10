use crate::viewport::render_rect::RenderRect;

#[test]
fn clips_a_rect_to_its_surface() {
  let rect: RenderRect = RenderRect {
    x: -10,
    y: 20,
    width: 100,
    height: 50,
  };

  assert_eq!(
    rect.clip(60, 60),
    Some(RenderRect {
      x: 0,
      y: 20,
      width: 60,
      height: 40
    })
  );
  assert_eq!(rect.clip(10, 10), None);
}
