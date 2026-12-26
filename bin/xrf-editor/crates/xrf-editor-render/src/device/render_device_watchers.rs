use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tauri::ipc::Channel;
use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderDeviceReport, RenderDeviceSink};

use crate::renderer::Renderer;

/// Channels of the pages watching the renderer's GPU, one per window, each sent the device when it changes.
///
/// A send to a page that is gone still succeeds, so a channel is dropped when its page reloads or its window closes.
#[derive(Clone, Default)]
pub struct RenderDeviceWatchers {
  channels: Arc<Mutex<HashMap<String, Channel<Option<RenderDeviceReport>>>>>,
}

impl RenderDeviceWatchers {
  /// Sends `channel` the current device of `renderer` and every later change, replacing the window's earlier channel.
  pub(crate) fn watch(&self, window: &str, channel: Channel<Option<RenderDeviceReport>>, renderer: &Renderer) {
    // The current device is read and sent under the lock that changes are sent under, so the page misses none.
    let mut channels: MutexGuard<'_, HashMap<String, Channel<Option<RenderDeviceReport>>>> = self.lock();

    if let Err(error) = channel.send(renderer.describe_device()) {
      log::warn!("Window '{window}' cannot be told the renderer's device: {error}");

      return;
    }

    channels.insert(window.to_string(), channel);

    log::info!("Window '{window}' watches the renderer's device");
  }

  /// Drops the channel of the window labelled `window`.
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
