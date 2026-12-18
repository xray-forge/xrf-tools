use crate::context::gpu_context::GpuContext;
use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::pool::readback_pool::ReadbackPool;
use crate::tests::support::test_context::create_test_context;

/// Bytes a test's buffer holds, a copy's row alignment.
const SIZE: u64 = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as u64;

/// Clears `readback` as a frame's copy into it would land, submits it and waits for it mapped.
fn map_copy(context: &GpuContext, readback: &GpuReadback) {
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  encoder.clear_buffer(readback.get_buffer(), 0, None);
  readback.mark_recorded();
  context.queue.submit([encoder.finish()]);
  readback.request();
  context
    .device
    .poll(wgpu::PollType::wait_indefinitely())
    .expect("the GPU to finish");
}

#[test]
fn leases_a_returned_buffer_again_for_a_copy_of_its_size() {
  let Some(context) = create_test_context("to lease readback buffers") else {
    return;
  };
  let pool: ReadbackPool = ReadbackPool::new(context.device);
  let first: GpuReadback = pool.lease(SIZE);
  let buffer: wgpu::Buffer = first.get_buffer().clone();

  drop(first);

  assert_eq!(pool.count_idle(), 1, "a free buffer goes back to the pool");

  let other: GpuReadback = pool.lease(SIZE * 2);

  assert_eq!(pool.count_idle(), 1, "a copy of another size takes a buffer of its own");
  assert_ne!(other.get_buffer(), &buffer);

  let again: GpuReadback = pool.lease(SIZE);

  assert_eq!(pool.count_idle(), 0);
  assert_eq!(
    again.get_buffer(),
    &buffer,
    "the idle buffer of its size is leased again"
  );
}

#[test]
fn keeps_out_a_buffer_a_copy_is_still_on_its_way_into() {
  let Some(context) = create_test_context("to lease readback buffers") else {
    return;
  };
  let pool: ReadbackPool = ReadbackPool::new(context.device);
  let readback: GpuReadback = pool.lease(SIZE);

  readback.mark_recorded();
  drop(readback);

  assert_eq!(
    pool.count_idle(),
    0,
    "a buffer whose copy may still land is not leased again"
  );
}

#[test]
fn takes_back_a_mapped_buffer_unmapped_for_the_next_copy() {
  let Some(context) = create_test_context("to lease readback buffers") else {
    return;
  };
  let pool: ReadbackPool = ReadbackPool::new(context.device.clone());
  let readback: GpuReadback = pool.lease(SIZE);

  map_copy(&context, &readback);

  assert!(readback.is_back(), "the copy is mapped");

  // Dropped mapped and unread, as a reader that let a copy go unread does.
  drop(readback);

  assert_eq!(pool.count_idle(), 1);

  let again: GpuReadback = pool.lease(SIZE);

  map_copy(&context, &again);

  assert_eq!(
    again.take(<[u8]>::len).map(|read| read.expect("the copy reads")),
    Some(SIZE as usize),
    "the buffer maps again, so it came back unmapped"
  );
}

#[test]
fn drops_a_buffer_idle_for_its_frames() {
  let Some(context) = create_test_context("to lease readback buffers") else {
    return;
  };
  let pool: ReadbackPool = ReadbackPool::new(context.device);

  drop(pool.lease(SIZE));

  for _ in 1..ReadbackPool::IDLE_FRAMES {
    pool.end_frame();
  }

  assert_eq!(pool.count_idle(), 1, "kept until its last idle frame");

  pool.end_frame();

  assert_eq!(pool.count_idle(), 0, "dropped once idle for its frames");
}

#[test]
fn lets_a_copy_outlive_its_pool() {
  let Some(context) = create_test_context("to lease readback buffers") else {
    return;
  };
  let pool: ReadbackPool = ReadbackPool::new(context.device.clone());
  let readback: GpuReadback = pool.lease(SIZE);

  drop(pool);
  map_copy(&context, &readback);

  assert_eq!(
    readback.take(<[u8]>::len).map(|read| read.expect("the copy reads")),
    Some(SIZE as usize),
    "a copy whose GPU state went still reads, and drops its buffer"
  );
}
