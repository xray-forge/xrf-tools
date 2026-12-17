use std::thread;

use xrf_error::XrfResult;
use xrf_renderer_core::RayQueryDevice;

use crate::ray::ray_backend::RayBackend;
use crate::ray::ray_tracing::RayTracing;

#[test]
fn starts_one_gpu_for_every_step_asking_at_once() {
  let tracing: RayTracing = RayTracing::new(RayBackend::Auto, None, None);
  let (first, second): (XrfResult<&RayQueryDevice>, XrfResult<&RayQueryDevice>) = thread::scope(|scope| {
    let other = scope.spawn(|| tracing.start_gpu());

    (tracing.start_gpu(), other.join().expect("the other step asks"))
  });

  match (first, second) {
    (Ok(first), Ok(second)) => {
      assert!(std::ptr::eq(first, second));
      assert!(tracing.is_on_gpu());
    }
    // On a machine where no GPU traces rays, both are told why alike.
    (Err(first), Err(second)) => {
      assert_eq!(first.to_string(), second.to_string());
      assert!(!tracing.is_on_gpu());
    }
    (first, second) => panic!("the steps were answered apart: {first:?}, {second:?}"),
  }
}

#[test]
fn starts_no_gpu_on_the_cpu() {
  assert!(!RayTracing::on_cpu().is_on_gpu());
}
