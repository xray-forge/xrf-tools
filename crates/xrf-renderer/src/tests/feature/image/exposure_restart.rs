use std::time::{Duration, Instant};

use crate::contract::feature::lighting::model::render_color_space::RenderColorSpace;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::feature::image::exposure::exposure_feature::ExposureFeature;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::tests::support::test_context::create_test_context;

// Two sequences from one time must start from the same exposure, whatever came before them.
#[test]
fn a_restarted_exposure_takes_its_next_measure_whole() {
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

  exposure.restart(ViewRestart::Motion);
  exposure.prepare(queue, &engine, false, frame(4));

  assert_eq!(
    exposure.params.blend, 1.0,
    "the engine's exposure takes the measure whole"
  );

  exposure.prepare(queue, &engine, false, frame(5));

  assert!(exposure.params.blend < 1.0, "and eases again after");

  for index in 6..10 {
    exposure.prepare(queue, &physical, false, frame(index));
  }

  assert_eq!(exposure.get_histogram().snap, 0.0, "the physical exposure eases");

  exposure.restart(ViewRestart::Motion);
  exposure.prepare(queue, &physical, false, frame(10));

  assert_eq!(
    exposure.get_histogram().snap,
    1.0,
    "the physical exposure takes the measure whole"
  );

  exposure.prepare(queue, &physical, false, frame(11));

  assert_eq!(exposure.get_histogram().snap, 0.0, "and eases again after");
}
