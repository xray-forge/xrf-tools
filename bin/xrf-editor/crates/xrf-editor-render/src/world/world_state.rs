use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_renderer_contract::RenderWorld;
use xrf_streaming::LoadWorkers;
use xrf_world::World;

/// The world the renderer draws, which the camera, weather and show commands steer; the render thread holds it while it
/// advances every viewport and scene before a frame. A clone steers the same world.
#[derive(Clone)]
pub struct WorldState {
  world: Arc<Mutex<World>>,
}

impl WorldState {
  /// A world whose levels stream on `workers`.
  pub fn new(workers: LoadWorkers) -> Self {
    Self {
      world: Arc::new(Mutex::new(World::new(workers))),
    }
  }

  /// The same world as the render thread advances it.
  pub fn as_render_world(&self) -> Arc<Mutex<dyn RenderWorld>> {
    Arc::clone(&self.world) as Arc<Mutex<dyn RenderWorld>>
  }

  /// The same world, for what shows it models of its own.
  pub(crate) fn share(&self) -> Arc<Mutex<World>> {
    Arc::clone(&self.world)
  }

  /// The world, locked for a command.
  pub fn lock(&self) -> MutexGuard<'_, World> {
    xrf_profiler::scope!("lock world");

    self.world.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Runs `read` over the world on the execution pool, so a command waiting for the render thread's frame to let go of
  /// it holds no async worker meanwhile.
  pub async fn read<T, F>(&self, execution: &ExecutionState, what: &str, read: F) -> TauriResult<T>
  where
    F: FnOnce(&World) -> T + Send + 'static,
    T: Send + 'static,
  {
    let world: Self = self.clone();

    execution.run_blocking(what, move || read(&world.lock())).await
  }
}
