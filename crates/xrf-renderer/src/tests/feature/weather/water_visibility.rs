use xrf_renderer_core::{FrameGraph, GraphBindings, GraphBuffer, GraphCompileOptions, GraphRuntime};

use crate::context::gpu_context::GpuContext;
use crate::feature::weather::water::reflection::water_visibility::WaterVisibility;
use crate::feature::weather::water::reflection::water_visibility_hold::WaterVisibilityHold;
use crate::tests::support::test_context::create_test_context;

/// Submits a frame copying the marked word out, as a frame does, without asking for the copy.
fn submit_copy(context: &GpuContext, runtime: &mut GraphRuntime, visibility: &WaterVisibility) {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();
  let seen: GraphBuffer = bindings.import_buffer(&mut graph, "water seen", &visibility.seen);

  visibility.add_readback(&mut graph, seen);

  let commands: Vec<wgpu::CommandBuffer> = graph
    .compile(&GraphCompileOptions::default())
    .unwrap()
    .execute((&context.device, &context.queue), runtime, &bindings)
    .unwrap()
    .commands;

  context.queue.submit(commands);
}

/// Copies the marked word out as a frame does, asks for the copy, waits for it, and takes it.
fn read_back(context: &GpuContext, runtime: &mut GraphRuntime, visibility: &mut WaterVisibility) {
  submit_copy(context, runtime, visibility);
  visibility.request();
  context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
  visibility.take_readback();
}

// A view's water counts as seen from its first frame, so nothing is missing while the first reads are on their way.
#[test]
fn counts_the_water_seen_from_the_start() {
  assert!(WaterVisibilityHold::default().is_visible());
}

// Water passing out of sight for a moment keeps being traced; only reads in a row showing none drop it.
#[test]
fn counts_the_water_unseen_only_once_reads_in_a_row_show_none() {
  let mut hold: WaterVisibilityHold = WaterVisibilityHold::default();

  for _ in 1..WaterVisibilityHold::HOLD_READS {
    hold.see_nothing();
  }

  assert!(hold.is_visible(), "held one read short of the hold");

  hold.see();

  for _ in 1..WaterVisibilityHold::HOLD_READS {
    hold.see_nothing();
  }

  assert!(hold.is_visible(), "a read showing water starts the hold over");

  hold.see_nothing();

  assert!(!hold.is_visible());

  hold.see();

  assert!(hold.is_visible(), "a read showing water counts it seen at once");
}

// The word a frame marks is read back as seen, and cleared once copied out, so the frames after read none of it.
#[test]
fn reads_the_marked_word_back_and_clears_it() {
  let Some(context) = create_test_context("to read back with") else {
    return;
  };
  let scope: wgpu::ErrorScopeGuard = context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let mut runtime: GraphRuntime = GraphRuntime::new(&context.device, &context.queue);
  let mut visibility: WaterVisibility = WaterVisibility::new(&context.device);

  for _ in 0..WaterVisibilityHold::HOLD_READS {
    assert!(visibility.is_visible());
    read_back(&context, &mut runtime, &mut visibility);
  }

  assert!(!visibility.is_visible(), "no pixel marked the word");

  context.queue.write_buffer(&visibility.seen, 0, &1_u32.to_le_bytes());
  read_back(&context, &mut runtime, &mut visibility);

  assert!(visibility.is_visible(), "a pixel marked the word");

  for _ in 0..WaterVisibilityHold::HOLD_READS {
    read_back(&context, &mut runtime, &mut visibility);
  }

  assert!(!visibility.is_visible(), "the mark was cleared once copied out");
  assert!(pollster::block_on(scope.pop()).is_none());
}

// A view whose frames end without asking for their copy, as a capture's, draws its water as seen however the reads
// before left it, so it never draws the cheaper reflection over water that shows.
#[test]
fn counts_the_water_seen_once_a_copy_goes_unasked() {
  let Some(context) = create_test_context("to read back with") else {
    return;
  };
  let scope: wgpu::ErrorScopeGuard = context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let mut runtime: GraphRuntime = GraphRuntime::new(&context.device, &context.queue);
  let mut visibility: WaterVisibility = WaterVisibility::new(&context.device);

  for _ in 0..WaterVisibilityHold::HOLD_READS {
    read_back(&context, &mut runtime, &mut visibility);
  }

  assert!(!visibility.is_visible(), "no pixel marked the word");

  submit_copy(&context, &mut runtime, &visibility);
  context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
  visibility.take_readback();

  assert!(visibility.is_visible(), "a copy never asked for counts the water seen");

  for _ in 0..WaterVisibilityHold::HOLD_READS {
    submit_copy(&context, &mut runtime, &visibility);
    visibility.take_readback();
  }

  assert!(visibility.is_visible(), "frames that are never read back keep it seen");

  // An abandoned frame frees its copy for the next, which reads back as any other.
  visibility.abandon();

  for _ in 0..WaterVisibilityHold::HOLD_READS {
    read_back(&context, &mut runtime, &mut visibility);
  }

  assert!(!visibility.is_visible(), "frames read back again decide it");
  assert!(pollster::block_on(scope.pop()).is_none());
}
