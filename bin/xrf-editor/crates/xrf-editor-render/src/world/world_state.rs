use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_renderer_contract::RenderWorld;
use xrf_streaming::LoadWorkers;
use xrf_world::World;

/// Shared handle to the world the renderer draws, steered by the camera, weather and show commands.
///
/// The render thread locks the world while it advances every viewport and scene before a frame. A clone shares the same
/// world.
#[derive(Clone)]
pub struct WorldState {
  world: Arc<Mutex<World>>,
}

impl WorldState {
  /// Creates a world whose levels stream on `workers`.
  pub fn new(workers: LoadWorkers) -> Self {
    Self {
      world: Arc::new(Mutex::new(World::new(workers))),
    }
  }

  /// Returns the world as the render thread advances it.
  pub fn as_render_world(&self) -> Arc<Mutex<dyn RenderWorld>> {
    Arc::clone(&self.world) as Arc<Mutex<dyn RenderWorld>>
  }

  /// Returns the shared world, for icon renderers that show their own models in it.
  pub(crate) fn share(&self) -> Arc<Mutex<World>> {
    Arc::clone(&self.world)
  }

  /// Locks the world for a command.
  pub fn lock(&self) -> MutexGuard<'_, World> {
    xrf_profiler::scope!("lock world");

    self.world.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Runs `read` over the world on the execution pool, so waiting for the render thread's lock blocks no async worker.
  pub async fn read<T, F>(&self, execution: &ExecutionState, what: &str, read: F) -> TauriResult<T>
  where
    F: FnOnce(&World) -> T + Send + 'static,
    T: Send + 'static,
  {
    let world: Self = self.clone();

    execution.run_blocking(what, move || read(&world.lock())).await
  }
}
