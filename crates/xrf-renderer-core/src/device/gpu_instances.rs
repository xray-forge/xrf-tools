use std::sync::{Mutex, MutexGuard, PoisonError};

/// Creates a process's graphics instances one at a time.
///
/// Creating an instance makes the Vulkan loader ask every installed driver for its extensions, and a driver may return
/// `VK_INCOMPLETE` when two threads ask at once. AMD's `amdvlk64.dll` does so even on a machine drawing on another GPU.
/// wgpu then treats Vulkan as missing, and the caller gets no GPU.
pub struct GpuInstances;

impl GpuInstances {
  /// Runs `create`, which makes a wgpu instance or a wrapper of one, while no other instance is being created.
  pub fn create<T>(create: impl FnOnce() -> T) -> T {
    static CREATION: Mutex<()> = Mutex::new(());

    // The lock guards only the order, so a panic in one creation does not affect the next.
    let _creation: MutexGuard<'_, ()> = CREATION.lock().unwrap_or_else(PoisonError::into_inner);

    create()
  }
}
