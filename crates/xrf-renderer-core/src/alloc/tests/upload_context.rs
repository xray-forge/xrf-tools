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
fn makes_a_large_upload_at_its_own_size() {
  let Some((device, _)) = create_device() else {
    return;
  };
  let size: u64 = 16 * 1024 * 1024 + 4;
  let staged: StagingBuffer = UploadContext::new(&device)
    .stage("test", size, |_| {})
    .expect("the upload stages");

  assert_eq!(staged.get_size(), size);
}

#[test]
fn frees_the_longest_idle_buffers_only_to_make_another() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let uploads: UploadContext = UploadContext::new(&device);
  let stage = |size: u64| -> StagingBuffer { uploads.stage("test", size, |_| {}).expect("the upload stages") };
  let size: u64 = 16 * 1024 * 1024;
  // One more than may stay idle beside a new buffer.
  let staged: Vec<StagingBuffer> = (0..17).map(|_| stage(size)).collect();
  let buffers: Vec<wgpu::Buffer> = staged.iter().map(|staged| staged.get_buffer().clone()).collect();

  for staged in staged {
    copy(&device, &queue, staged, 4);
  }

  let reused: Vec<StagingBuffer> = (0..17).map(|_| stage(size)).collect();

  assert!(
    reused
      .iter()
      .zip(&buffers)
      .all(|(reused, buffer)| reused.get_buffer() == buffer)
  );

  for staged in reused {
    copy(&device, &queue, staged, 4);
  }

  // None of them is small enough for this one, so it is made, and the two longest idle make room for it.
  stage(4);

  assert_eq!(stage(size).get_buffer(), &buffers[2]);
}
