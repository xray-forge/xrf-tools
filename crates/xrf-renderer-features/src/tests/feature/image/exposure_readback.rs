use std::time::Instant;

use xrf_renderer_contract::{RenderColorSpace, RenderViewOptions};
use xrf_renderer_scene::fixtures::test_context::create_test_context;
use xrf_renderer_scene::fixtures::test_context::wait_for_readbacks;

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::image::exposure::exposure_feature::ExposureFeature;
use crate::feature::view::view_feature::ViewFeature;

fn copy_out(device: &wgpu::Device, queue: &wgpu::Queue, exposure: &mut ExposureFeature, adapted: f32) {
  let state: ExposureState = ExposureState {
    adapted,
    used: adapted,
    key: -2.0,
    bright: 1.0,
  };
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

  queue.write_buffer(&exposure.state, 0, bytemuck::bytes_of(&state));
  exposure.record_readback(&mut encoder, &exposure.state);
  queue.submit([encoder.finish()]);
  exposure.end_frame();
}

/// A state copied out under the other colour space must never set the exposure, even when it is still pending at the
/// switch; one copied out since is used.
#[test]
fn a_color_space_switch_drops_what_was_metered_before_it() {
  let Some(context) = create_test_context("to read back with") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let engine: RenderViewOptions = RenderViewOptions::default();
  let mut physical: RenderViewOptions = RenderViewOptions::default();

  physical.features.color_space = RenderColorSpace::Linear;

  let now: Instant = Instant::now();
  let mut exposure: ExposureFeature = ExposureFeature::new(device, queue);

  let start: f32 = exposure.prepare(queue, &physical, false, now).pre_exposure.current;
  let metered: f32 = start * 4096.0;

  // Read back by the switch to the engine's light.
  copy_out(device, queue, &mut exposure, metered);
  wait_for_readbacks(&context);
  exposure.prepare(queue, &engine, false, now);

  assert_eq!(
    exposure.prepare(queue, &physical, false, now).pre_exposure.current,
    start
  );

  // Pending across both switches, and read back only after them.
  copy_out(device, queue, &mut exposure, metered);
  exposure.prepare(queue, &engine, false, now);
  exposure.prepare(queue, &physical, false, now);
  wait_for_readbacks(&context);

  let decided: ExposureDecisions = exposure.prepare(queue, &physical, false, now);

  assert_eq!(decided.pre_exposure.current, start);
  assert_eq!(decided.metering.land, None);

  // Copied out under linear lighting since.
  copy_out(device, queue, &mut exposure, metered);
  wait_for_readbacks(&context);

  let decided: ExposureDecisions = exposure.prepare(queue, &physical, false, now);

  assert_eq!(decided.pre_exposure.current, metered);
  assert_eq!(decided.metering.bright, Some(2.0));
}
