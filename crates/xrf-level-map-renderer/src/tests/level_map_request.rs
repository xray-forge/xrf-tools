use xrf_level_source::LevelMapArea;
use xrf_renderer_contract::{RENDER_MAP_MOST_PIXELS, RenderMapCapture};

use crate::request::{LEVEL_MAP_DEFAULT_SETTLE_FRAMES, LevelMapPlan, LevelMapRequest};

const ZATON: LevelMapArea = LevelMapArea {
  min_x: -600.0,
  min_z: -615.0,
  max_x: 600.0,
  max_z: 585.0,
};

fn new_request(area: LevelMapArea, long_side: u32) -> LevelMapRequest {
  LevelMapRequest {
    area,
    bottom: -20.0,
    top: 80.0,
    long_side,
    supersampling: None,
    settle_frames: LEVEL_MAP_DEFAULT_SETTLE_FRAMES,
    is_grassed: false,
  }
}

fn new_area(max_x: f32, max_z: f32) -> LevelMapArea {
  LevelMapArea {
    min_x: 0.0,
    min_z: 0.0,
    max_x,
    max_z,
  }
}

#[test]
fn follows_the_shape_of_the_area_on_the_shorter_side() {
  let get_size = |area: LevelMapArea, long_side: u32| -> (u32, u32) {
    let plan: LevelMapPlan = new_request(area, long_side).plan().unwrap();

    (plan.width, plan.height)
  };

  assert_eq!(get_size(ZATON, 2048), (2048, 2048));
  assert_eq!(get_size(new_area(300.0, 200.0), 4096), (4096, 2731));
  assert_eq!(get_size(new_area(200.0, 300.0), 4096), (2731, 4096));
  assert_eq!(get_size(new_area(10_000.0, 1.0), 1024), (1024, 1));
}

#[test]
fn plans_the_tiles_and_the_ground_of_a_pixel() {
  let plan: LevelMapPlan = new_request(new_area(300.0, 200.0), 4096).plan().unwrap();

  assert_eq!(plan.tiles, 4);
  assert!((plan.metres_per_pixel - 300.0 / 4096.0).abs() < 1e-9);
  assert_eq!(new_request(ZATON, 2048).plan().unwrap().tiles, 1);
}

#[test]
fn supersamples_only_what_every_gpu_draws() {
  let get_factors = |long_side: u32| -> (u32, Vec<u32>) {
    let request: LevelMapRequest = new_request(ZATON, long_side);

    assert_eq!(request.plan().unwrap().supersampling, request.get_supersampling());

    (request.get_supersampling(), request.list_supersamplings())
  };

  assert_eq!(get_factors(1024), (2, vec![1, 2, 4]));
  assert_eq!(get_factors(4096), (2, vec![1, 2]));
  assert_eq!(get_factors(8192), (1, vec![1, 2]));
}

#[test]
fn asks_the_renderer_for_the_area_at_its_size() {
  let request: LevelMapRequest = LevelMapRequest {
    supersampling: Some(4),
    is_grassed: true,
    ..new_request(ZATON, 1024)
  };

  assert_eq!(
    request.to_capture().unwrap(),
    RenderMapCapture {
      min_x: -600.0,
      min_z: -615.0,
      max_x: 600.0,
      max_z: 585.0,
      bottom: -20.0,
      top: 80.0,
      width: 1024,
      height: 1024,
      supersampling: 4,
      settle_frames: 16,
      is_grassed: true,
    }
  );
}

#[test]
fn refuses_what_describes_no_map() {
  let request: LevelMapRequest = new_request(ZATON, 2048);

  assert!(new_request(new_area(0.0, 10.0), 2048).plan().is_err());
  assert!(LevelMapRequest { top: -20.0, ..request }.plan().is_err());
  assert!(
    LevelMapRequest {
      bottom: f32::NAN,
      ..request
    }
    .plan()
    .is_err()
  );
  assert!(new_request(new_area(f32::INFINITY, 10.0), 2048).plan().is_err());
  assert!(
    LevelMapRequest {
      top: f32::INFINITY,
      ..request
    }
    .plan()
    .is_err()
  );
  assert!(new_request(ZATON, 0).plan().is_err());
  assert!(new_request(ZATON, RENDER_MAP_MOST_PIXELS + 1).plan().is_err());

  for factor in [0, 3, 4] {
    assert!(
      LevelMapRequest {
        supersampling: Some(factor),
        ..request
      }
      .plan()
      .is_err()
    );
  }
}
