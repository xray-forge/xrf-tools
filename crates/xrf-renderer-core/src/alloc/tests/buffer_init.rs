use crate::alloc::BufferInit;
use crate::alloc::tests::gpu_allocators::read_back;
use crate::device::GpuErrorScopes;
use crate::tests::test_device::create_device;

fn describe(contents: &[u8]) -> wgpu::util::BufferInitDescriptor<'_> {
  wgpu::util::BufferInitDescriptor {
    label: Some("test"),
    contents,
    usage: wgpu::BufferUsages::COPY_SRC,
  }
}

#[test]
fn pads_the_contents_it_writes_to_whole_words() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let scopes: GpuErrorScopes = GpuErrorScopes::push(&device);
  let buffer: wgpu::Buffer = BufferInit::create(&device, &describe(&[1, 2, 3, 4, 5]));

  assert_eq!(BufferInit::create(&device, &describe(&[])).size(), 0);
  assert_eq!(read_back(&device, &queue, &buffer), [1, 2, 3, 4, 5, 0, 0, 0]);
  assert!(scopes.pop().is_none());
}

/// A size no device makes stands in for one it has no memory for: either leaves the buffer invalid.
#[test]
fn a_buffer_the_gpu_refuses_is_reported_and_never_ends_the_process() {
  let Some((device, _)) = create_device() else {
    return;
  };
  let size: u64 = (device.limits().max_buffer_size + 1).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT);
  let scopes: GpuErrorScopes = GpuErrorScopes::push(&device);

  assert!(BufferInit::stage(&device, "test", size, |_| panic!("nothing to write")).is_err());
  assert!(scopes.pop().is_some());

  device.destroy();
  BufferInit::create(&device, &describe(&[1; 4]));

  assert!(BufferInit::try_create(&device, &describe(&[1; 4])).is_err());
  assert!(BufferInit::stage(&device, "test", 4, |_| panic!("nothing to write")).is_err());
}
