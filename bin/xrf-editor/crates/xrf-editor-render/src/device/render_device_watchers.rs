use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tauri::ipc::Channel;
use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderDeviceReport, RenderDeviceSink};

use crate::renderer::Renderer;

/// The pages watching the GPU the renderer draws on, one channel for each window's page, each told the device as it
/// changes. A page loading over a window or the window going lets its channel go, since a send to a page that went
/// still succeeds.
#[derive(Clone, Default)]
pub struct RenderDeviceWatchers {
  channels: Arc<Mutex<HashMap<String, Channel<Option<RenderDeviceReport>>>>>,
}

impl RenderDeviceWatchers {
  /// Tells `channel` the device `renderer` draws on now and every change from then on, in place of the channel the
  /// window's page watched with before.
  pub(crate) fn watch(&self, window: &str, channel: Channel<Option<RenderDeviceReport>>, renderer: &Renderer) {
    // Read and told under the lock a change is told under, so the page misses no change between the two.
    let mut channels: MutexGuard<'_, HashMap<String, Channel<Option<RenderDeviceReport>>>> = self.lock();

    if let Err(error) = channel.send(renderer.describe_device()) {
      log::warn!("Window '{window}' cannot be told the renderer's device: {error}");

      return;
    }

    channels.insert(window.to_string(), channel);

    log::info!("Window '{window}' watches the renderer's device");
  }

  /// Lets go of the channel of the window labelled `window`, whose page went.
  pub fn forget_window(&self, window: &str) {
    self.lock().remove(window);
  }

  fn lock(&self) -> MutexGuard<'_, HashMap<String, Channel<Option<RenderDeviceReport>>>> {
    self.channels.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl RenderDeviceSink for RenderDeviceWatchers {
  fn send(&self, device: Option<&RenderDeviceReport>) {
    self
      .lock()
      .retain(|window, channel| match channel.send(device.cloned()) {
        Ok(()) => true,
        Err(error) => {
          log::warn!("Window '{window}' stopped watching the renderer's device: {error}");

          false
        }
      });
  }
}
