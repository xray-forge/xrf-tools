use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use image::RgbaImage;
use xrf_error::XrfResult;
use xrf_item::ItemCells;
use xrf_renderer::{CaptureEvent, EmbeddedShaders, RenderCommand, RenderQueue};
use xrf_renderer_contract::{
  LibraryLocator, RenderFrameRate, RenderSettings, RenderViewportId, RenderWorkers, RenderWorld,
};
use xrf_renderer_host::{OffscreenWindowHost, ShaderOverrides};
use xrf_vfs::{XraySearch, XrayVfsHost};
use xrf_world::{World, WorldModelPose};

use crate::picture::IconPicture;
use crate::renderer::icon_renderer_sink::IconRendererSink;
use crate::scene::{IconModel, ModelScene};
use crate::settings::IconSettings;

/// A renderer drawing icons one after another with no window, for a host that shows no model: the GPU starts with the
/// first icon and stops as this is dropped.
pub struct IconRenderer {
  queue: RenderQueue,
  world: Arc<Mutex<World>>,
  vfs: Arc<XrayVfsHost>,
  sink: IconRendererSink,
}

impl IconRenderer {
  const VIEWPORT: RenderViewportId = RenderViewportId(1);

  /// How long the renderer may say nothing of an icon before it is given up: the first one waits for every pipeline to
  /// compile, which a driver that keeps none takes tens of seconds over.
  const STALL: Duration = Duration::from_secs(180);

  /// How long the GPU may take to be let go.
  const STOP: Duration = Duration::from_secs(5);

  /// Opens a renderer working on `workers`, its native libraries found by `libraries`, over the files of `vfs`.
  pub fn new(vfs: Arc<XrayVfsHost>, workers: RenderWorkers, libraries: Arc<dyn LibraryLocator>) -> Self {
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(World::new(workers.clone())));
    let queue: RenderQueue = RenderQueue::new(workers, libraries, Arc::clone(&world) as Arc<Mutex<dyn RenderWorld>>);
    let sink: IconRendererSink = IconRendererSink::default();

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
    // Laid out nowhere, so its captures alone are drawn.
    queue.send(RenderCommand::Attach {
      id: Self::VIEWPORT,
      host: Arc::new(OffscreenWindowHost::new(0, 0)),
      sink: Box::new(sink.clone()),
    });
    world
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .attach(Self::VIEWPORT, Box::new(sink.clone()));

    Self {
      queue,
      world,
      vfs,
      sink,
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

  /// Draws the icon of `model` over `cells`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error where nothing of the model shows from the view asked for, another where the renderer
  /// cannot draw, which no other model would change.
  pub fn render(&self, model: &IconModel, settings: &IconSettings, cells: ItemCells) -> XrfResult<RgbaImage> {
    let scene: ModelScene = ModelScene::new(Arc::clone(model.get_scene()), Arc::clone(&self.vfs), 0.0);

    {
      let mut world = self.world.lock().unwrap_or_else(PoisonError::into_inner);

      world.show_level(Self::VIEWPORT, Some(Arc::new(scene)));
      world.pose_model(
        Self::VIEWPORT,
        &WorldModelPose {
          hidden_bones: model.get_hidden_bones().to_vec(),
          ..WorldModelPose::default()
        },
      );
    }

    let (events, heard): (_, Receiver<CaptureEvent>) = channel();

    self.queue.send(RenderCommand::CaptureObject {
      id: Self::VIEWPORT,
      capture: settings.to_capture(cells, model.get_sphere()),
      events,
    });

    IconPicture::receive(&heard, Self::STALL, || self.sink.take_failure())
  }
}

impl Drop for IconRenderer {
  fn drop(&mut self) {
    self
      .world
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .detach(Self::VIEWPORT);
    self.queue.stop(Self::STOP);
  }
}
