use std::thread;
use std::time::{Duration, Instant};

use xrf_renderer_contract::StaticSectorSize;
use xrf_renderer_core::{FrameEncoder, UploadContext};
use xrf_streaming::LoadWorkers;

use crate::scene::level::load::level_geometry_staging::LevelGeometryStaging;
use crate::scene::static_scene::geometry::static_arena_growth_plan::StaticArenaGrowthPlan;
use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_workers::create_workers;

/// Longest a loader takes to make the buffers.
const WAIT: Duration = Duration::from_secs(10);

#[test]
fn makes_a_levels_room_on_a_loader_until_none_is_missing() {
  let Some(context) = create_test_context("to grow the geometry") else {
    return;
  };
  let workers: LoadWorkers = create_workers();
  let mut staging: LevelGeometryStaging = LevelGeometryStaging::new();
  let mut geometry: StaticGeometry = StaticGeometry::new(&context.device);
  let mut encoder: FrameEncoder = FrameEncoder::new(&context.device, FrameEncoder::create_belt(&context.device));
  let size: StaticSectorSize = StaticSectorSize {
    baked_vertices: 100_000,
    mesh_vertices: 10,
    indices: 200_000,
  };
  let plans: Vec<StaticArenaGrowthPlan> = geometry.plan_reserve(&context.device.limits(), &size).unwrap();

  assert_eq!(plans.len(), 2, "the few instanced vertices fit already");

  staging.submit(&workers, &UploadContext::new(&context.device), plans);

  assert!(staging.is_growing());

  let started: Instant = Instant::now();

  while staging.is_growing() {
    assert!(started.elapsed() < WAIT, "The loader made no buffers");

    for growth in staging.take_grown() {
      geometry.adopt(&mut encoder, growth);
    }

    thread::sleep(Duration::from_millis(1));
  }

  assert!(
    geometry
      .plan_reserve(&context.device.limits(), &size)
      .unwrap()
      .is_empty()
  );
}
