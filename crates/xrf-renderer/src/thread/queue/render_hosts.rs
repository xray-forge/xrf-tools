use std::sync::{Arc, Mutex};

use xrf_cache::DerivedDataCache;
use xrf_renderer_contract::{LibraryLocator, RenderWorld};

use crate::thread::queue::render_device_state::RenderDeviceState;

/// Application services for the render thread: its native libraries, the world to draw, the optional cache for the
/// driver's pipelines, and the record of the device in use.
pub(crate) struct RenderHosts {
  pub libraries: Arc<dyn LibraryLocator>,
  pub world: Arc<Mutex<dyn RenderWorld>>,
  pub derived_data: Option<Arc<dyn DerivedDataCache>>,
  pub device: Arc<RenderDeviceState>,
}
