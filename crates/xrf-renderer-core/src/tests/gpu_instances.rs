use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use crate::device::GpuInstances;

#[test]
fn makes_one_instance_at_a_time() {
  let making: AtomicUsize = AtomicUsize::new(0);

  thread::scope(|scope| {
    for _ in 0..8 {
      scope.spawn(|| {
        GpuInstances::create(|| {
          assert_eq!(
            making.fetch_add(1, Ordering::SeqCst),
            0,
            "another instance is being made"
          );
          thread::sleep(Duration::from_millis(2));
          making.fetch_sub(1, Ordering::SeqCst);
        });
      });
    }
  });
}
