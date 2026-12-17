use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderColorSpace, RenderLightLevel, RenderViewOptions};

use crate::feature::image::exposure::exposure_feature::ExposureFeature;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::tests::support::test_context::create_test_context;

// A lightning strike reads as a flash: the physical levels' law takes no step while a bolt lights the frame, nor a
// moment after, then steps on; the authored levels keep the engine's own adaptation through it, as the engine does.
#[test]
fn a_strike_holds_the_physical_law_where_it_stands() {
  let Some(context) = create_test_context("to adapt with") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut physical: RenderViewOptions = RenderViewOptions::default();
  let start: Instant = Instant::now();
  let frame = |index: u64| start + Duration::from_millis(index * 16);

  physical.features.color_space = RenderColorSpace::Linear;
  physical.features.light_level = RenderLightLevel::Physical;

  let mut exposure: ExposureFeature = ExposureFeature::new(device, queue);

  exposure.prepare(queue, &physical, false, frame(0));
  exposure.prepare(queue, &physical, false, frame(1));

  assert!(exposure.get_histogram().delta > 0.0, "the law steps between strikes");

  exposure.prepare(queue, &physical, true, frame(2));

  assert_eq!(exposure.get_histogram().delta, 0.0, "a strike holds it");

  // The strike's light is out; within the tail it still holds.
  exposure.prepare(queue, &physical, false, frame(10));

  assert_eq!(exposure.get_histogram().delta, 0.0, "and a moment after");

  exposure.prepare(queue, &physical, false, frame(30));

  assert!(exposure.get_histogram().delta > 0.0, "then it steps on");

  let mut authored: RenderViewOptions = physical.clone();

  authored.features.light_level = RenderLightLevel::Authored;
  exposure.prepare(queue, &authored, true, frame(31));

  assert!(
    exposure.get_histogram().engine_blend > 0.0,
    "the engine's adaptation moves through a strike"
  );
}

// A camera cutting away under a strike still takes the place it lands in whole, in the frame it lands, then holds there
// while the strike lasts.
#[test]
fn a_cut_under_a_strike_still_takes_its_measure_whole() {
  let Some(context) = create_test_context("to adapt with") else {
    return;
  };
  let queue: &wgpu::Queue = &context.queue;
  let mut options: RenderViewOptions = RenderViewOptions::default();
  let start: Instant = Instant::now();
  let mut exposure: ExposureFeature = ExposureFeature::new(&context.device, queue);

  options.features.color_space = RenderColorSpace::Linear;
  options.features.light_level = RenderLightLevel::Physical;

  exposure.prepare(queue, &options, false, start);
  exposure.restart(ViewRestart::Cut);
  exposure.prepare(queue, &options, true, start + Duration::from_millis(16));

  assert_eq!(exposure.get_histogram().snap, 1.0);

  exposure.prepare(queue, &options, true, start + Duration::from_millis(32));

  assert_eq!(exposure.get_histogram().snap, 0.0);
  assert_eq!(exposure.get_histogram().delta, 0.0);
}
