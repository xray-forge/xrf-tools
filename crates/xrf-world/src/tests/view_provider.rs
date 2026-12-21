use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraJump, CameraJumps};

use crate::camera::camera_controller::CameraController;
use crate::camera::camera_driver::CameraDriver;
use crate::contract::camera::world_camera::WorldCamera;
use crate::contract::camera::world_camera_command::WorldCameraCommand;
use crate::host::world_host_camera::WorldHostCamera;
use crate::host::world_host_clock::WorldHostClock;
use crate::host::world_host_view::WorldHostView;
use crate::host::world_view_provider::WorldViewProvider;
use crate::tests::fixtures::HeldViewProvider;
use crate::weather::weather_player::WeatherPlayer;

fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-4), "{actual} is not {expected}");
}

fn clock(hours: f32) -> WorldHostClock {
  WorldHostClock {
    time: hours * 3600.0,
    rate: 10.0,
  }
}

#[test]
fn draws_the_hosts_camera_in_the_renderers_space() {
  let provider: Arc<HeldViewProvider> = Arc::new(HeldViewProvider::default());
  let mut camera: CameraController = CameraController::default();

  camera.set_provider(Arc::clone(&provider) as Arc<dyn WorldViewProvider>);
  provider.set(WorldHostView {
    camera: WorldHostCamera {
      position: Vec3::new(1.0, 2.0, 3.0),
      forward: Vec3::X,
      ..WorldHostCamera::default()
    },
    clock: None,
    pause: None,
    jump: None,
    cut: 0,
    fade: 0.0,
  });
  camera.update(Instant::now(), Duration::from_millis(16), 600.0);

  let frame = camera.get_frame();

  // The engine's `z` runs the other way.
  assert_near(frame.position, Vec3::new(1.0, 2.0, -3.0));
  // The view looks down its `-z` along the forward given.
  assert_near(frame.view.transform_vector3(Vec3::X), Vec3::NEG_Z);
  assert_near(Vec3::from(camera.get_pose().target), Vec3::new(2.0, 2.0, -3.0));
  assert_eq!(frame.field_of_view, WorldHostCamera::default().field_of_view);
}

#[test]
fn hands_the_camera_back_when_one_is_described() {
  let mut camera: CameraController = CameraController::default();

  camera.set_provider(Arc::new(HeldViewProvider::default()));
  assert!(matches!(camera.driver, CameraDriver::Host(_)));

  camera.describe(WorldCamera::Orbit {
    position: [0.0, 0.0, 4.0],
    target: [0.0; 3],
    field_of_view: 45.0,
    near: 0.1,
    far: 100.0,
  });
  assert!(matches!(camera.driver, CameraDriver::Orbit(_)));
  assert_eq!(camera.get_clock(), None);
}

/// The camera's frames count each jump its host declares, and each change of what drives it as a cut, across drivers,
/// and tell whether the driver declares them all.
#[test]
fn counts_each_jump_declared_or_made_by_a_change_of_driver() {
  let provider: Arc<HeldViewProvider> = Arc::new(HeldViewProvider::default());
  let mut camera: CameraController = CameraController::default();
  let update = |camera: &mut CameraController, jump: Option<CameraJump>| -> CameraJumps {
    provider.set(WorldHostView {
      jump,
      ..WorldHostView::default()
    });
    camera.update(Instant::now(), Duration::from_millis(16), 600.0);
    camera.get_frame().jumps
  };

  // The world's own camera declares every jump it makes; a host that declares none leaves the renderer to guess.
  assert_eq!(
    camera.get_jumps(),
    CameraJumps {
      is_complete: true,
      ..CameraJumps::default()
    }
  );

  camera.set_provider(Arc::clone(&provider) as Arc<dyn WorldViewProvider>);

  let hosted: CameraJumps = camera.get_jumps();

  assert!(!hosted.is_complete);

  assert_eq!(hosted.find_since(&CameraJumps::default()), Some(CameraJump::Cut));
  assert_eq!(update(&mut camera, None), hosted, "a move");

  let snapped: CameraJumps = update(&mut camera, Some(CameraJump::Snap));

  assert_eq!(snapped.find_since(&hosted), Some(CameraJump::Snap));
  assert_eq!(
    update(&mut camera, Some(CameraJump::Cut)).find_since(&snapped),
    Some(CameraJump::Cut)
  );

  let before: CameraJumps = camera.get_jumps();

  camera.release_provider();
  assert_eq!(
    camera.get_jumps().find_since(&before),
    Some(CameraJump::Cut),
    "back to the world's camera"
  );

  let released: CameraJumps = camera.get_jumps();

  camera.release_provider();
  camera.update(Instant::now(), Duration::from_millis(16), 600.0);
  assert_eq!(
    camera.get_jumps(),
    released,
    "nothing to let go of, and a flight only moves"
  );
  camera.command(WorldCameraCommand::Dolly { step: 2.0 });
  assert_eq!(camera.get_jumps(), released, "a dolly only moves");
  camera.command(WorldCameraCommand::Reset);
  assert_eq!(
    camera.get_jumps().find_since(&released),
    Some(CameraJump::Cut),
    "back to its start"
  );
}

#[test]
fn weather_follows_the_hosts_clock_running_on_or_seeking() {
  let mut player: WeatherPlayer = WeatherPlayer::default();

  // From noon to ten in the morning is most of a day ahead: a seek.
  player.follow_clock(Some(clock(10.0)));
  assert!((player.get_time() - 10.0 * 3600.0).abs() < 1e-2);
  assert_eq!(player.get_clock_rate(), 10.0);

  // Half an hour on is run, across midnight as well.
  player.follow_clock(Some(clock(10.5)));
  assert!((player.get_time() - 10.5 * 3600.0).abs() < 1e-2);

  player.follow_clock(Some(clock(23.9)));
  player.follow_clock(Some(clock(0.2)));
  assert!((player.get_time() - 0.2 * 3600.0).abs() < 1e-2);

  // Run across midnight it stands at the host's very time, so the same clock read again, as while a game is paused, is
  // no step back.
  for seconds in [86_399.95, 0.1] {
    player.follow_clock(Some(WorldHostClock {
      time: seconds,
      rate: 10.0,
    }));
  }

  assert_eq!(player.get_time(), 0.1);

  // Let go, it runs its own clock, paused by default.
  player.follow_clock(None);
  assert_eq!(player.get_clock_rate(), 0.0);
}

// The host's number for its latest cut rides each frame's jumps as the host last gave it, and its fade the frame; the
// world's own cameras number none and fade none.
#[test]
fn carries_the_number_its_host_gave_the_latest_cut() {
  let provider: Arc<HeldViewProvider> = Arc::new(HeldViewProvider::default());
  let mut camera: CameraController = CameraController::default();

  assert_eq!(camera.get_jumps().declared, 0);

  camera.set_provider(Arc::clone(&provider) as Arc<dyn WorldViewProvider>);
  provider.set(WorldHostView {
    jump: Some(CameraJump::Cut),
    cut: 7,
    fade: 1.0,
    ..WorldHostView::default()
  });
  camera.update(Instant::now(), Duration::from_millis(16), 600.0);

  assert_eq!(camera.get_frame().jumps.declared, 7);
  assert!(
    (camera.get_frame().fade - 1.0).abs() < 1e-6,
    "the frame drawing the cut fades with it"
  );

  camera.release_provider();

  assert_eq!(camera.get_jumps().declared, 0);
  assert!(camera.get_frame().fade.abs() < 1e-6);
}
