use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use image::RgbaImage;
use xrf_error::XrfResult;
use xrf_item::{Item, ItemCells};
use xrf_renderer::{CaptureEvent, RenderCommand, RenderQueue};
use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_host::OffscreenWindowHost;
use xrf_world::{World, WorldModelPose};

use crate::picture::IconPicture;
use crate::renderer::icon_renderer_sink::IconRendererSink;
use crate::scene::{IconModel, ModelFiles, ModelScene};
use crate::settings::{IconQuality, IconRenderConfig, IconSettings};

/// Draws icons one after another through a running renderer, in a viewport of its own no window shows: what the
/// renderer's other viewports draw goes on meanwhile. Its viewport goes as this is dropped.
pub struct IconRenderer {
  queue: RenderQueue,
  world: Arc<Mutex<World>>,
  viewport: RenderViewportId,
  sink: IconRendererSink,
  /// Held while an icon is drawn, by every icon renderer sharing it.
  turn: Arc<Mutex<()>>,
}

impl IconRenderer {
  /// How long the renderer may say nothing of an icon before it is given up: the first one waits for every pipeline to
  /// compile, which a driver that keeps none takes tens of seconds over.
  const STALL: Duration = Duration::from_secs(180);

  /// Opens `viewport`, one no other part of the host uses, in the renderer `queue` reaches and the `world` it draws.
  ///
  /// The world hears the viewport last shown a level unless its host names one (`World::set_listener`), so a host that
  /// plays sound names its own.
  pub fn attach(queue: RenderQueue, world: Arc<Mutex<World>>, viewport: RenderViewportId) -> Self {
    let sink: IconRendererSink = IconRendererSink::default();

    // Laid out nowhere, so its captures alone are drawn.
    queue.send(RenderCommand::Attach {
      id: viewport,
      host: Arc::new(OffscreenWindowHost::new(0, 0)),
      sink: Box::new(sink.clone()),
    });

    let renderer: Self = Self {
      queue,
      world,
      viewport,
      sink,
      turn: Arc::default(),
    };

    renderer.lock_world().attach(viewport, Box::new(renderer.sink.clone()));

    renderer
  }

  /// Draws each icon in turn with whatever else shares `turn`. A renderer captures one thing at a time and refuses a
  /// second, so a host drawing icons from several places at once gives them all one.
  #[must_use]
  pub fn with_turn(mut self, turn: Arc<Mutex<()>>) -> Self {
    self.turn = turn;

    self
  }

  /// Draws the icon of `model` over `cells`, waiting for it. The model is let go once drawn, so nothing of it stays on
  /// the GPU.
  ///
  /// # Errors
  ///
  /// Returns an invalid error where nothing of the model shows from the view asked for, another where the renderer
  /// cannot draw, which no other model would change.
  pub fn render(&mut self, model: &IconModel, settings: &IconSettings, cells: ItemCells) -> XrfResult<RgbaImage> {
    let scene: ModelScene = ModelScene::new(Arc::clone(model.get_scene()), Arc::clone(model.get_vfs()), 0.0)
      .with_texture_lod(settings.quality.texture_lod);
    let turn: Arc<Mutex<()>> = Arc::clone(&self.turn);
    let _turn: MutexGuard<'_, ()> = turn.lock().unwrap_or_else(PoisonError::into_inner);

    {
      let mut world: MutexGuard<'_, World> = self.lock_world();

      world.show_level(self.viewport, Some(Arc::new(scene)));
      world.pose_model(
        self.viewport,
        &WorldModelPose {
          hidden_bones: model.get_hidden_bones().to_vec(),
          ..WorldModelPose::default()
        },
      );
    }

    let (events, heard): (_, Receiver<CaptureEvent>) = channel();

    self.queue.send(RenderCommand::CaptureObject {
      id: self.viewport,
      capture: settings.to_capture(cells, model.get_sphere()),
      events,
    });

    let icon: XrfResult<RgbaImage> = IconPicture::receive(&heard, Self::STALL, || self.sink.take_failure());

    self.lock_world().show_level(self.viewport, None);

    icon
  }

  /// Draws the icon of `item` over its cells at `quality`, from its model among `files` as `render` says, waiting for
  /// it.
  ///
  /// # Errors
  ///
  /// As [`Self::render`], and an error when the model does not read.
  pub fn render_item(
    &mut self,
    item: &Item,
    render: &IconRenderConfig,
    quality: IconQuality,
    files: &ModelFiles,
  ) -> XrfResult<RgbaImage> {
    self.render(
      &IconModel::read_item(item, render, files)?,
      &render.to_settings(quality),
      item.icon.cells,
    )
  }

  fn lock_world(&self) -> MutexGuard<'_, World> {
    self.world.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Drop for IconRenderer {
  fn drop(&mut self) {
    self.lock_world().detach(self.viewport);
    self.queue.send(RenderCommand::Detach { id: self.viewport });
  }
}
