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

/// A renderer drawing icons alone, for a host that runs none. It stops as this is dropped.
pub struct OffscreenRenderer {
  queue: RenderQueue,
  icons: IconRenderer,
}

impl OffscreenRenderer {
  const VIEWPORT: RenderViewportId = RenderViewportId(1);

  /// How long the GPU may take to be let go.
  const STOP: Duration = Duration::from_secs(5);

  /// Opens a renderer working on `workers`, its native libraries found by `libraries`.
  pub fn new(workers: LoadWorkers, libraries: Arc<dyn LibraryLocator>) -> Self {
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(World::new(workers.clone())));
    let queue: RenderQueue = RenderQueue::new(workers, libraries, Arc::clone(&world) as Arc<Mutex<dyn RenderWorld>>);

    queue.send(RenderCommand::Settings {
      settings: RenderSettings {
        // Nobody watches its frames, so none waits for a display.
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

  /// Draws with the shader sources the tree `search` reads holds, as the game and the editor draw it.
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

  /// What draws its icons.
  pub fn get_icons(&mut self) -> &mut IconRenderer {
    &mut self.icons
  }
}

impl Drop for OffscreenRenderer {
  fn drop(&mut self) {
    self.queue.stop(Self::STOP);
  }
}
