use xrf_error::XrfError;

use crate::ray::ray_device::RayDevice;
use crate::ray::ray_trace_device::RayTraceDevice;

#[test]
fn falls_back_to_the_cpu_keeping_why_no_gpu_started() {
  let device: RayDevice<()> = RayDevice::or_cpu(Err(XrfError::unsupported("no GPU traces rays here")));
  let traced_on: &RayTraceDevice = device.get_traced_on();

  assert!(device.get_gpu().is_none());
  assert_eq!(traced_on.to_string(), "the CPU");
  assert!(
    traced_on
      .get_fallback()
      .is_some_and(|reason| reason.contains("no GPU traces rays here")),
    "{traced_on:?}"
  );
}

#[test]
fn names_no_fallback_where_none_happened() {
  let gpu: RayTraceDevice = RayTraceDevice::Gpu {
    name: String::from("A GPU (Vulkan)"),
  };

  assert_eq!(gpu.to_string(), "A GPU (Vulkan)");
  assert_eq!(gpu.get_fallback(), None);
  assert_eq!(RayTraceDevice::Cpu { fallback: None }.get_fallback(), None);
}
