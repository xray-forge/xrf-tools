use crate::view::render_show_flags::RenderShowFlags;

#[test]
fn a_viewport_drawing_a_level_as_it_opens_draws_it_throughout() {
  let show: RenderShowFlags = RenderShowFlags::default();

  assert!(show.is_level_drawn(true), "an editor watches it stream in");
  assert!(show.is_level_drawn(false));
}

#[test]
fn a_viewport_waiting_for_a_level_draws_its_page_alone_until_it_stands_ready() {
  let show: RenderShowFlags = RenderShowFlags {
    is_opening_drawn: false,
    ..RenderShowFlags::default()
  };

  assert!(!show.is_level_drawn(true), "the level still opens");
  assert!(show.is_level_drawn(false));
}
