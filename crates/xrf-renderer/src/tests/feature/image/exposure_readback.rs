use std::time::Instant;

use xrf_renderer_contract::{RenderColorSpace, RenderViewOptions};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::image::exposure::exposure_feature::ExposureFeature;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_frame_end::ViewFrameEnd;
use crate::tests::support::test_context::create_test_context;

/// Puts a state metering `adapted` into the exposure's state and copies it out as a frame does, asking for it back.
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
  exposure.end_frame(&mut ViewFrameEnd { depth: None });
}

/// A change of colour space starts the physical exposure afresh: a state copied out under the other model, back by the
/// switch or still on its way then, never sets the scale the light is written at or what the pictures are shown by,
/// while a state copied out since is taken as before. Skipped, and says so, on a machine with no adapter at all.
#[test]
fn a_color_space_switch_drops_what_was_metered_before_it() {
  let Some(context) = create_test_context("to read back with") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let wait = || device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
  let engine: RenderViewOptions = RenderViewOptions::default();
  let mut physical: RenderViewOptions = RenderViewOptions::default();

  physical.features.color_space = RenderColorSpace::Linear;

  let now: Instant = Instant::now();
  let mut exposure: ExposureFeature = ExposureFeature::new(device, queue);

  let start: f32 = exposure.prepare(queue, &physical, false, now).pre_exposure.current;
  let metered: f32 = start * 4096.0;

  // Back by the switch to the engine's light.
  copy_out(device, queue, &mut exposure, metered);
  wait();
  exposure.prepare(queue, &engine, false, now);

  assert_eq!(
    exposure.prepare(queue, &physical, false, now).pre_exposure.current,
    start
  );

  // Still on its way across both switches, back only after them.
  copy_out(device, queue, &mut exposure, metered);
  exposure.prepare(queue, &engine, false, now);
  exposure.prepare(queue, &physical, false, now);
  wait();

  let decided: ExposureDecisions = exposure.prepare(queue, &physical, false, now);

  assert_eq!(decided.pre_exposure.current, start);
  assert_eq!(decided.metering.land, None);

  // Copied out under linear lighting since.
  copy_out(device, queue, &mut exposure, metered);
  wait();

  let decided: ExposureDecisions = exposure.prepare(queue, &physical, false, now);

  assert_eq!(decided.pre_exposure.current, metered);
  assert_eq!(decided.metering.bright, Some(2.0));
}
