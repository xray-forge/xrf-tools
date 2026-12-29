use bytemuck::AnyBitPattern;

use crate::frame::readback::gpu_readback::GpuReadback;

/// Waits for the GPU and returns what it copied into `readback`, a buffer of `GpuReadback::create_buffer`.
///
/// Unlike a `GpuReadback`, a bare buffer needs no `wait_for_readbacks`: wgpu marks it mapped before the wait returns,
/// whichever thread runs its callback.
#[track_caller]
pub(crate) fn read_mapped<T: AnyBitPattern>(device: &wgpu::Device, readback: &wgpu::Buffer) -> Vec<T> {
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device
    .poll(wgpu::PollType::wait_indefinitely())
    .expect("the GPU to finish");

  let bytes: wgpu::BufferView = readback.slice(..).get_mapped_range().expect("the copy to be mapped");

  bytemuck::cast_slice(&bytes).to_vec()
}

/// Copies a part of a buffer back from the GPU, waits for it and returns it.
#[track_caller]
pub(crate) fn read_buffer<T: AnyBitPattern>(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  part: wgpu::BufferSlice<'_>,
) -> Vec<T> {
  let size: u64 = part.size();
  let readback: wgpu::Buffer = GpuReadback::create_buffer(device, "test readback", size);
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.copy_buffer_to_buffer(part.buffer(), part.offset(), &readback, 0, size);
  queue.submit([encoder.finish()]);

  read_mapped(device, &readback)
}
