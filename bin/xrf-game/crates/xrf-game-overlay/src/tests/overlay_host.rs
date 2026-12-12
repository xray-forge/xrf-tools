use std::time::{Duration, Instant};

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformPointer, PlatformScancode};
use xrf_renderer_contract::RenderUiOverlayVertex;

use crate::content::overlay_work_area::OverlayWorkArea;
use crate::host::overlay_build::OverlayBuild;
use crate::host::overlay_build_times::OverlayBuildTimes;
use crate::host::overlay_frame::OverlayFrame;
use crate::host::overlay_host::OverlayHost;
use crate::host::overlay_setup::OverlaySetup;
use crate::input::overlay_hold::OverlayHold;
use crate::input::overlay_holds::OverlayHolds;
use crate::input::overlay_taken::OverlayTaken;
use crate::input::overlay_view::OverlayView;
use crate::part::overlay_loading::OverlayLoading;
use crate::part::overlay_toast::OverlayToast;
use crate::tests::fixtures::{self, EmptyContent, TestContent, VIEW};

/// Tools mode on alone.
const TOOLS: OverlayHolds = OverlayHolds {
  is_drawer: false,
  is_tools: true,
  is_screen: false,
  is_menu: false,
};

fn create_loading() -> OverlayLoading {
  OverlayLoading {
    title: String::from("Loading zaton"),
    detail: String::from("Reading the level"),
    progress: 0.5,
  }
}

#[test]
fn names_the_hold_in_front_by_escapes_order_and_picks_under_the_developers_alone() {
  assert_eq!(OverlayHolds::default().get_front(), None);
  assert!(!OverlayHolds::default().is_any());

  for (index, hold) in OverlayHold::ORDER.into_iter().enumerate() {
    // Every hold behind this one shut.
    let holds: OverlayHolds = OverlayHold::ORDER[index..]
      .iter()
      .fold(OverlayHolds::default(), |holds, hold| OverlayHolds {
        is_drawer: holds.is_drawer || *hold == OverlayHold::Drawer,
        is_tools: holds.is_tools || *hold == OverlayHold::Tools,
        is_screen: holds.is_screen || *hold == OverlayHold::Screen,
        is_menu: holds.is_menu || *hold == OverlayHold::Menu,
      });

    assert_eq!(holds.get_front(), Some(hold), "{holds:?}");
    // The drawer or tools mode among them picks; a screen or the menu alone does not.
    assert_eq!(holds.is_picking(), index < 2, "{holds:?}");
  }
}

#[test]
fn keeps_input_while_anything_holds_and_asks_the_front_closed_by_escape() {
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());
  let forward = || fixtures::press(PlatformScancode(26));
  let close = || fixtures::press(PlatformScancode::ESCAPE);
  let screen: OverlayHolds = OverlayHolds {
    is_screen: true,
    is_menu: true,
    ..OverlayHolds::default()
  };

  assert_eq!(
    host.take(&forward(), VIEW, OverlayHolds::default()),
    OverlayTaken::Passed
  );
  assert_eq!(host.take(&close(), VIEW, OverlayHolds::default()), OverlayTaken::Passed);
  assert_eq!(host.take(&forward(), VIEW, screen), OverlayTaken::Kept);
  assert_eq!(
    host.take(&close(), VIEW, screen),
    OverlayTaken::CloseAsked(OverlayHold::Screen)
  );
  assert_eq!(
    host.take(&fixtures::create_key(PlatformScancode::ESCAPE, false), VIEW, screen),
    OverlayTaken::Kept,
    "its release asks nothing"
  );
  assert!(OverlayTaken::CloseAsked(OverlayHold::Menu).is_kept());
  assert!(!OverlayTaken::Passed.is_kept());
}

#[test]
fn tracks_a_modifier_held_before_anything_holds_and_lets_all_go_on_focus_loss() {
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());
  let shift: PlatformScancode = PlatformScancode(229);

  host.take(&fixtures::press(shift), VIEW, OverlayHolds::default());

  assert_eq!(host.get_modifiers(), egui::Modifiers::SHIFT);

  host.take(&fixtures::create_key(shift, false), VIEW, TOOLS);

  assert_eq!(host.get_modifiers(), egui::Modifiers::NONE);

  host.take(&fixtures::press(shift), VIEW, TOOLS);
  host.take(
    &PlatformEvent {
      at: Duration::ZERO,
      kind: PlatformEventKind::Focused { is_focused: false },
    },
    VIEW,
    TOOLS,
  );

  assert_eq!(host.get_modifiers(), egui::Modifiers::NONE, "its release never arrives");
}

#[test]
fn gives_the_screens_the_corners_taken_and_paints_none_over_a_load() {
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());
  let mut content: TestContent = TestContent {
    is_cornered: true,
    ..TestContent::default()
  };

  assert!(fixtures::count_red(&fixtures::draw(&mut host, OverlayBuild::over(VIEW), &mut content)) > 0);

  let corner: egui::Rect = content
    .corners
    .and_then(|corners| corners.bottom_right)
    .expect("the bottom right corner");

  assert!(
    corner.right() <= 1280.0 && corner.bottom() <= 720.0 && corner.left() > 640.0,
    "{corner:?}"
  );

  let loading: OverlayLoading = create_loading();
  let mut content: TestContent = TestContent::default();
  let built: Vec<RenderUiOverlayVertex> = fixtures::draw(
    &mut host,
    OverlayBuild {
      loading: Some(&loading),
      ..OverlayBuild::over(VIEW)
    },
    &mut content,
  );

  assert_eq!(fixtures::count_red(&built), 0);
  assert_eq!(content.corners, None, "never asked to paint");
}

#[test]
fn stands_the_paused_banner_at_the_screens_centre_at_every_size_and_scale_while_paused() {
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());
  let mut content: TestContent = TestContent {
    is_cornered: true,
    ..TestContent::default()
  };
  let views: [OverlayView; 3] = [
    VIEW,
    OverlayView {
      width: 640,
      height: 720,
      ..VIEW
    },
    OverlayView {
      width: 3840,
      height: 2160,
      scale: 2.0,
      ..VIEW
    },
  ];
  let mut build = |view: OverlayView, is_paused: bool| -> OverlayWorkArea {
    fixtures::draw(
      &mut host,
      OverlayBuild {
        notice: Some("Window input is off"),
        is_paused,
        ..OverlayBuild::over(view)
      },
      &mut content,
    );

    host.get_work_area()
  };

  for view in views {
    let work_area: OverlayWorkArea = build(view, true);
    let shown: egui::Rect = work_area.pause.expect("the banner");
    let scale: f32 = view.get_scale();
    let centre: egui::Pos2 = egui::pos2(view.width as f32 / scale / 2.0, view.height as f32 / scale / 2.0);

    assert!(shown.width() > 0.0, "drawn: {work_area:?}");
    assert!(
      shown.center().distance(centre) < 1.0,
      "at the screen's centre {centre:?}: {work_area:?}"
    );
  }

  assert_eq!(build(VIEW, false).pause, None, "gone once the game plays");
}

#[test]
fn stands_the_notice_over_the_load_view() {
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());
  let loading: OverlayLoading = create_loading();

  fixtures::draw(
    &mut host,
    OverlayBuild {
      loading: Some(&loading),
      notice: Some("Window input is off"),
      ..OverlayBuild::over(VIEW)
    },
    &mut TestContent::default(),
  );

  let work_area: OverlayWorkArea = host.get_work_area();

  assert!(
    work_area
      .notice
      .is_some_and(|notice| work_area.free.contains_rect(notice)),
    "{work_area:?}"
  );
}

#[test]
fn shows_a_toast_while_the_drawer_is_shut_a_failure_in_the_error_colour_until_its_time() {
  let error: [u8; 4] = egui::Visuals::dark().error_fg_color.to_array();
  let is_error = |vertices: &[RenderUiOverlayVertex]| vertices.iter().any(|vertex| vertex.color == error);
  let toast = |is_failed: bool, at: Instant| OverlayToast {
    line: String::from("render.texture_lod = 2"),
    is_failed,
    at,
  };
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());
  let draw = |host: &mut OverlayHost, holds: OverlayHolds| {
    fixtures::draw(
      host,
      OverlayBuild {
        holds,
        ..OverlayBuild::over(VIEW)
      },
      &mut EmptyContent,
    )
  };
  let plain: usize = draw(&mut host, OverlayHolds::default()).len();

  host.toast(toast(false, Instant::now()));

  let shown: Vec<RenderUiOverlayVertex> = draw(&mut host, OverlayHolds::default());

  assert!(shown.len() > plain, "{} over {plain}", shown.len());
  assert!(!is_error(&shown));

  host.toast(toast(true, Instant::now()));

  assert!(
    is_error(&draw(&mut host, OverlayHolds::default())),
    "a failure in the error colour"
  );

  // Past its time it is gone, by the build alone.
  let old: Instant = Instant::now()
    .checked_sub(OverlayToast::LIFE + Duration::from_secs(1))
    .expect("a clock this far on");

  host.toast(toast(false, old));

  assert_eq!(draw(&mut host, OverlayHolds::default()).len(), plain);

  // None while the drawer shows the answer in its log; opening it lets a toast shown go.
  let drawer: OverlayHolds = OverlayHolds {
    is_drawer: true,
    ..OverlayHolds::default()
  };

  host.toast(toast(true, Instant::now()));

  assert!(!is_error(&draw(&mut host, drawer)));
  assert!(
    !is_error(&draw(&mut host, OverlayHolds::default())),
    "let go, not kept for later"
  );
}

#[test]
fn keeps_a_click_on_the_view_under_a_picking_hold_alone() {
  let click = |host: &mut OverlayHost, holds: OverlayHolds| {
    let button = |is_down: bool| PlatformEvent {
      at: Duration::ZERO,
      kind: PlatformEventKind::MouseButton {
        button: xrf_game_platform::PlatformMouseButton::Left,
        is_down,
        x: 640.0,
        y: 600.0,
      },
    };
    let build: OverlayBuild<'_> = OverlayBuild {
      holds,
      ..OverlayBuild::over(VIEW)
    };

    fixtures::draw(host, build, &mut TestContent::default());
    host.take(
      &PlatformEvent {
        at: Duration::ZERO,
        kind: PlatformEventKind::MouseMoved {
          position: Some(PlatformPointer { x: 640.0, y: 600.0 }),
          dx: 0.0,
          dy: 0.0,
        },
      },
      VIEW,
      holds,
    );
    host.take(&button(true), VIEW, holds);
    host.take(&button(false), VIEW, holds);
    host.build(build, &mut TestContent::default());
    host.take_view_click()
  };
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());

  assert!(click(&mut host, TOOLS).is_some(), "tools mode picks");

  for holds in [
    OverlayHolds::default(),
    OverlayHolds {
      is_screen: true,
      ..OverlayHolds::default()
    },
    OverlayHolds {
      is_menu: true,
      ..OverlayHolds::default()
    },
  ] {
    assert_eq!(click(&mut host, holds), None, "{holds:?}");
  }
}

#[test]
fn frames_send_the_font_atlas_first_then_meshes() {
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());
  let mut content: TestContent = TestContent {
    is_cornered: true,
    ..TestContent::default()
  };
  let first: OverlayFrame = host.build(OverlayBuild::over(VIEW), &mut content);

  assert!(!first.textures.set.is_empty());

  // egui sizes a new area on its first pass without drawing it.
  let frame: OverlayFrame = host.build(OverlayBuild::over(VIEW), &mut content);

  assert!(!frame.ui_overlay.meshes.is_empty());
  assert!(
    frame
      .ui_overlay
      .meshes
      .iter()
      .all(|mesh| mesh.indices.iter().all(|index| (*index as usize) < mesh.vertices.len()))
  );
}

#[test]
fn times_each_build_by_its_run_and_its_tessellation_and_nothing_before_the_first() {
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());

  assert_eq!(host.get_build_times(), OverlayBuildTimes::default());

  let began: Instant = Instant::now();

  drop(host.build(
    OverlayBuild::over(VIEW),
    &mut TestContent {
      is_cornered: true,
      ..TestContent::default()
    },
  ));

  let took: Duration = began.elapsed();
  let times: OverlayBuildTimes = host.get_build_times();

  // The first build lays the font atlas out, so its run takes some time on any machine.
  assert!(times.run > Duration::ZERO, "{times:?}");
  assert!(times.run + times.tessellation <= took, "{times:?} within {took:?}");
}
