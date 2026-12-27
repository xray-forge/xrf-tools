use std::time::{Duration, Instant};

use crate::alloc::tests::gpu_allocators::read_back;
use crate::alloc::{StagingBuffer, UploadContext};
use crate::tests::test_device::create_device;

fn copy(device: &wgpu::Device, queue: &wgpu::Queue, staged: StagingBuffer, size: u64) -> wgpu::Buffer {
  let target: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("target"),
    size,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

  encoder.copy_buffer_to_buffer(staged.get_buffer(), 0, &target, 0, size);
  staged.recall(&encoder);
  queue.submit([encoder.finish()]);
  device
    .poll(wgpu::PollType::wait_indefinitely())
    .expect("the copy finishes");

  target
}

#[test]
fn writes_an_upload_into_the_buffer_of_a_finished_one() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let uploads: UploadContext = UploadContext::new(&device);
  let stage = |value: u8, size: u64| -> StagingBuffer {
    uploads
      .stage("test", size, |mapped| {
        mapped.slice(..).copy_from_slice(&vec![value; size as usize]);
      })
      .expect("the upload stages")
  };

  let first: StagingBuffer = stage(1, 256);
  let buffer: wgpu::Buffer = first.get_buffer().clone();

  assert_eq!(read_back(&device, &queue, &copy(&device, &queue, first, 256)), [1; 256]);

  let second: StagingBuffer = stage(2, 128);

  assert_eq!(second.get_buffer(), &buffer);
  // The first buffer is still waiting for its copy.
  assert_ne!(stage(3, 128).get_buffer(), &buffer);
  assert_eq!(
    read_back(&device, &queue, &copy(&device, &queue, second, 128)),
    [2; 128]
  );
}

#[test]
fn lets_go_of_a_buffer_once_it_stands_idle() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let uploads: UploadContext = UploadContext::new(&device);
  let staged: StagingBuffer = uploads.stage("test", 4, |_| {}).expect("the upload stages");

  copy(&device, &queue, staged, 4);

  assert!(uploads.take_stale(Instant::now()).is_none());

  let later: Instant = Instant::now() + Duration::from_secs(60);
  let stale: wgpu::Buffer = uploads.take_stale(later).expect("an idle buffer");

  uploads.free(stale);

  assert!(uploads.take_stale(later).is_none());
}

#[test]
fn makes_an_upload_too_large_to_keep_at_its_own_size_and_lets_go_of_it_at_once() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let uploads: UploadContext = UploadContext::new(&device);
  let size: u64 = 16 * 1024 * 1024 + 4;
  let staged: StagingBuffer = uploads.stage("test", size, |_| {}).expect("the upload stages");

  assert_eq!(staged.get_size(), size);

  copy(&device, &queue, staged, 4);

  assert!(uploads.take_stale(Instant::now()).is_some());
}

#[test]
fn keeps_a_bounded_amount_idle() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let uploads: UploadContext = UploadContext::new(&device);
  let size: u64 = 16 * 1024 * 1024;
  let staged: Vec<StagingBuffer> = (0..17)
    .map(|_| uploads.stage("test", size, |_| {}).expect("the upload stages"))
    .collect();

  for staged in staged {
    copy(&device, &queue, staged, 4);
  }

  // Sixteen of them are the most kept.
  assert!(uploads.take_stale(Instant::now()).is_some());
  assert!(uploads.take_stale(Instant::now()).is_none());
}
