use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use xrf_math::glam::Vec3;

use crate::camera::camera_controller::CameraController;
use crate::contract::camera::world_camera::WorldCamera;
use crate::host::world_host_camera::WorldHostCamera;
use crate::host::world_host_clock::WorldHostClock;
use crate::host::world_host_view::WorldHostView;
use crate::host::world_view_provider::WorldViewProvider;
use crate::weather::weather_player::WeatherPlayer;

/// Host provider returning the last view it was given.
#[derive(Default)]
struct HeldViewProvider {
  view: Mutex<WorldHostView>,
}

impl HeldViewProvider {
  fn set(&self, view: WorldHostView) {
    *self.view.lock().unwrap_or_else(PoisonError::into_inner) = view;
  }
}

impl WorldViewProvider for HeldViewProvider {
  fn read(&self, _: Instant) -> WorldHostView {
    *self.view.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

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
    is_sound_held: false,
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
  assert!(matches!(camera, CameraController::Host(_)));

  camera.describe(WorldCamera::Orbit {
    position: [0.0, 0.0, 4.0],
    target: [0.0; 3],
    field_of_view: 45.0,
    near: 0.1,
    far: 100.0,
  });
  assert!(matches!(camera, CameraController::Orbit(_)));
  assert_eq!(camera.get_clock(), None);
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

  // Let go, it runs its own clock, paused by default.
  player.follow_clock(None);
  assert_eq!(player.get_clock_rate(), 0.0);
}
