use std::sync::{Arc, Mutex};

use crate::host::render_cache_store::RenderCacheStore;
use crate::host::library_locator::LibraryLocator;
use crate::host::world::render_world::RenderWorld;
use crate::thread::queue::render_device_state::RenderDeviceState;

/// What the application hands the render thread beside its commands: where it ships native libraries, the world it
/// draws, where it keeps the driver's compiled pipelines between runs (none where nothing keeps them), and where it
/// records the device it draws on.
pub(crate) struct RenderHosts {
  pub libraries: Arc<dyn LibraryLocator>,
  pub world: Arc<Mutex<dyn RenderWorld>>,
  pub store: Option<Arc<dyn RenderCacheStore>>,
  pub device: Arc<RenderDeviceState>,
}
