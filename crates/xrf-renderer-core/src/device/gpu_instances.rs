use std::sync::{Mutex, MutexGuard, PoisonError};

/// Makes a process's graphics instances one at a time.
///
/// Vulkan's loader asks every installed driver for its extensions as an instance is made, and a driver may answer
/// `VK_INCOMPLETE` where two threads ask at once, as AMD's `amdvlk64.dll` does even on a machine drawing on another
/// GPU. wgpu then takes Vulkan for missing, and whoever asked is left without a GPU.
pub struct GpuInstances;

impl GpuInstances {
  /// What `create` makes, an instance of wgpu's or of what wraps one, with no other being made meanwhile.
  pub fn create<T>(create: impl FnOnce() -> T) -> T {
    static CREATION: Mutex<()> = Mutex::new(());

    // Nothing is guarded but the order, so one creation's panic leaves the next as it was.
    let _creation: MutexGuard<'_, ()> = CREATION.lock().unwrap_or_else(PoisonError::into_inner);

    create()
  }
}
