use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use wgpu::util::StagingBelt;

use crate::alloc::FrameEncoder;
use crate::alloc::tests::gpu_allocators::{create_encoder, read_back};
use crate::tests::test_device::{create_device, create_own_device};

fn create_target(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
  device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("target"),
    size,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
    mapped_at_creation: false,
  })
}

#[test]
fn writes_more_than_a_chunk_holds() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let written: Vec<u32> = (0..(5 * FrameEncoder::CHUNK / 8) as u32).collect();
  let bytes: &[u8] = bytemuck::cast_slice(&written);
  let target: wgpu::Buffer = create_target(&device, bytes.len() as u64 + 4);
  let mut encoder: FrameEncoder = create_encoder(&device);

  encoder.write_buffer(&target, 4, bytes);
  queue.submit([encoder.finish().0]);

  assert!(read_back(&device, &queue, &target)[4..] == *bytes);
}

/// The frame still ends, whether or not the belt has a chunk, so the render thread can start the GPU again.
#[test]
fn drops_the_writes_of_a_frame_whose_gpu_is_lost() {
  let Some((device, queue)) = create_own_device() else {
    return;
  };
  let is_lost: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
  let lost: Arc<AtomicBool> = Arc::clone(&is_lost);

  device.set_device_lost_callback(move |_, _| lost.store(true, Ordering::Relaxed));

  let target: wgpu::Buffer = create_target(&device, 2 * FrameEncoder::CHUNK);
  let mut encoder: FrameEncoder = create_encoder(&device);

  encoder.write_buffer(&target, 0, &[1; 16]);
  device.destroy();
  encoder.write_buffer(&target, 16, &[2; 16]);
  encoder.write_buffer(&target, 0, &vec![3; 2 * FrameEncoder::CHUNK as usize]);

  let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

  queue.submit([commands]);

  // The next frame may begin before the loss is seen.
  let mut encoder: FrameEncoder = FrameEncoder::new(&device, belt);

  encoder.write_buffer(&target, 0, &[4; 16]);
  queue.submit([encoder.finish().0]);
  // The loss is reported once the work submitted before it is done.
  let _ = device.poll(wgpu::PollType::wait_indefinitely());

  assert!(is_lost.load(Ordering::Relaxed));
}
