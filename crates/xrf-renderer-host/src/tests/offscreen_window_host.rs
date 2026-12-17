use xrf_renderer_contract::RenderWindowHost;

use crate::window_host::offscreen_window_host::OffscreenWindowHost;

#[test]
fn is_drawn_at_the_size_it_is_given_and_presented_nowhere() {
  let host: OffscreenWindowHost = OffscreenWindowHost::new(640, 360);

  assert!(host.get_surface_target().is_none());
  assert!(!host.is_hidden(), "it is there to be drawn");
  assert_eq!(host.get_client_size(), (640, 360));

  host.set_size(1280, 720);

  assert_eq!(host.get_client_size(), (1280, 720));
}

#[test]
fn every_window_is_told_apart() {
  assert_ne!(
    OffscreenWindowHost::new(1, 1).get_key(),
    OffscreenWindowHost::new(1, 1).get_key()
  );
}
