use xrf_renderer_contract::{RenderRetainId, RenderViewportId};

use crate::viewport::viewport_windows::ViewportWindows;

#[test]
fn a_window_gives_up_only_its_own_viewports_in_attach_order() {
  let mut windows: ViewportWindows = ViewportWindows::default();

  windows.insert(RenderViewportId(3), "main");
  windows.insert(RenderViewportId(1), "main");
  windows.insert(RenderViewportId(2), "tool");

  assert_eq!(
    windows.take_window("main"),
    vec![RenderViewportId(1), RenderViewportId(3)]
  );
  assert_eq!(windows.take_window("main"), Vec::new());
  assert_eq!(windows.take_window("tool"), vec![RenderViewportId(2)]);
}

#[test]
fn a_viewport_detached_on_its_own_is_not_given_up_again() {
  let mut windows: ViewportWindows = ViewportWindows::default();

  windows.insert(RenderViewportId(1), "main");
  windows.insert(RenderViewportId(2), "main");

  assert_eq!(windows.remove(RenderViewportId(1)), Some("main".to_string()));
  assert_eq!(windows.remove(RenderViewportId(1)), None);
  assert_eq!(windows.take_window("main"), vec![RenderViewportId(2)]);
}

#[test]
fn the_exit_gives_up_every_viewport_and_retain_in_order() {
  let mut windows: ViewportWindows = ViewportWindows::default();

  windows.insert(RenderViewportId(2), "tool");
  windows.insert(RenderViewportId(1), "main");
  windows.insert_retain(RenderRetainId(1), "tool");

  assert_eq!(
    windows.take_all(),
    (vec![RenderViewportId(1), RenderViewportId(2)], vec![RenderRetainId(1)])
  );
  assert_eq!(windows.take_window("main"), Vec::new());
  assert_eq!(windows.take_window_retains("tool"), Vec::new());
}

#[test]
fn a_window_gives_up_only_its_own_retains_and_never_one_released() {
  let mut windows: ViewportWindows = ViewportWindows::default();

  windows.insert_retain(RenderRetainId(2), "main");
  windows.insert_retain(RenderRetainId(1), "main");
  windows.insert_retain(RenderRetainId(3), "tool");
  windows.insert(RenderViewportId(1), "main");

  assert_eq!(windows.remove_retain(RenderRetainId(2)), Some("main".to_string()));
  assert_eq!(windows.remove_retain(RenderRetainId(2)), None);
  assert_eq!(windows.take_window_retains("main"), vec![RenderRetainId(1)]);
  assert_eq!(
    windows.take_window("main"),
    vec![RenderViewportId(1)],
    "its viewports stay apart from its retains"
  );
  assert_eq!(windows.take_window_retains("tool"), vec![RenderRetainId(3)]);
}
