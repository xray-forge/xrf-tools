use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_renderer::{EmbeddedShaders, RenderCommand, RenderQueue};
use xrf_renderer_contract::{LibraryLocator, RenderFrameRate, RenderSettings, RenderViewportId, RenderWorld};
use xrf_renderer_host::ShaderOverrides;
use xrf_streaming::LoadWorkers;
use xrf_vfs::XraySearch;
use xrf_world::World;

use crate::renderer::IconRenderer;

/// Renderer that draws only icons, for a host that runs none; it stops on drop.
pub struct OffscreenRenderer {
  queue: RenderQueue,
  icons: IconRenderer,
}

impl OffscreenRenderer {
  const VIEWPORT: RenderViewportId = RenderViewportId(1);

  /// Longest wait for the GPU to be released.
  const STOP: Duration = Duration::from_secs(5);

  /// Starts a renderer that works on `workers` and finds its native libraries through `libraries`.
  pub fn new(workers: LoadWorkers, libraries: Arc<dyn LibraryLocator>) -> Self {
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(World::new(workers.clone())));
    let queue: RenderQueue = RenderQueue::new(workers, libraries, Arc::clone(&world) as Arc<Mutex<dyn RenderWorld>>);

    queue.send(RenderCommand::Settings {
      settings: RenderSettings {
        // No frame is displayed, so none waits for a display.
        frame_rate: RenderFrameRate {
          is_vsync: false,
          ..RenderFrameRate::default()
        },
        ..RenderSettings::default()
      },
    });

    Self {
      icons: IconRenderer::attach(queue.clone(), world, Self::VIEWPORT),
      queue,
    }
  }

  /// Replaces the built-in shaders with the sources in the tree behind `search`, as the game and the editor do.
  ///
  /// # Errors
  ///
  /// Returns an error when a shader source of the tree cannot be read.
  pub fn override_shaders(&self, search: &XraySearch) -> XrfResult {
    self.queue.send(RenderCommand::ShaderOverrides {
      modules: ShaderOverrides::read(search, EmbeddedShaders::list_names())?,
    });

    Ok(())
  }

  /// Returns the icon renderer.
  pub fn get_icons(&mut self) -> &mut IconRenderer {
    &mut self.icons
  }
}

impl Drop for OffscreenRenderer {
  fn drop(&mut self) {
    self.queue.stop(Self::STOP);
  }
}
