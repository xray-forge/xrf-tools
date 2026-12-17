use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderColorSpace, RenderViewOptions};

use crate::feature::image::exposure::exposure_feature::ExposureFeature;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::tests::support::test_context::create_test_context;

// Two sequences from one time must start from the same exposure, whatever came before them, and the place a camera cuts
// to is never shown by the light of the place it left.
#[test]
fn a_restarted_exposure_takes_its_next_measure_whole() {
  for restart in [ViewRestart::Motion, ViewRestart::Cut] {
    takes_its_next_measure_whole(restart);
  }
}

fn takes_its_next_measure_whole(restart: ViewRestart) {
  let Some(context) = create_test_context("to adapt with") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let engine: RenderViewOptions = RenderViewOptions::default();
  let mut physical: RenderViewOptions = RenderViewOptions::default();
  let start: Instant = Instant::now();
  let frame = |index: u32| start + Duration::from_millis(u64::from(index) * 16);

  physical.features.color_space = RenderColorSpace::Linear;

  let mut exposure: ExposureFeature = ExposureFeature::new(device, queue);

  for index in 0..4 {
    exposure.prepare(queue, &engine, false, frame(index));
  }

  assert!(exposure.params.blend < 1.0, "an adapting exposure eases");
  assert_eq!(exposure.params.snap, 0.0);

  exposure.restart(restart);
  exposure.prepare(queue, &engine, false, frame(4));

  assert_eq!(
    exposure.params.snap, 1.0,
    "the engine's exposure takes the measure whole"
  );

  exposure.prepare(queue, &engine, false, frame(5));

  assert_eq!(exposure.params.snap, 0.0, "and eases again after");

  for index in 6..10 {
    exposure.prepare(queue, &physical, false, frame(index));
  }

  assert_eq!(exposure.get_histogram().snap, 0.0, "the physical exposure eases");

  exposure.restart(restart);
  exposure.prepare(queue, &physical, false, frame(10));

  assert_eq!(
    exposure.get_histogram().snap,
    1.0,
    "the physical exposure takes the measure whole"
  );

  exposure.prepare(queue, &physical, false, frame(11));

  assert_eq!(exposure.get_histogram().snap, 0.0, "and eases again after");
}

// A scale held through a cut holds, and takes the measure whole once it adapts again.
#[test]
fn a_frozen_exposure_starts_over_once_it_adapts_again() {
  let Some(context) = create_test_context("to adapt with") else {
    return;
  };
  let queue: &wgpu::Queue = &context.queue;
  let options: RenderViewOptions = RenderViewOptions::default();
  let start: Instant = Instant::now();
  let mut exposure: ExposureFeature = ExposureFeature::new(&context.device, queue);

  exposure.prepare(queue, &options, false, start);
  exposure.set_frozen(true);
  exposure.restart(ViewRestart::Cut);
  exposure.prepare(queue, &options, false, start + Duration::from_millis(16));

  assert_eq!(exposure.params.snap, 0.0, "a frozen exposure takes nothing");

  exposure.set_frozen(false);
  exposure.prepare(queue, &options, false, start + Duration::from_millis(32));

  assert_eq!(exposure.params.snap, 1.0);
}
