use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_image::RgbaImage;
use xrf_item::{Item, ItemCells};
use xrf_renderer::{CaptureEvent, RenderCommand, RenderQueue};
use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_host::OffscreenWindowHost;
use xrf_world::{World, WorldModelPose};

use crate::picture::IconPicture;
use crate::renderer::icon_renderer_sink::IconRendererSink;
use crate::scene::{IconModel, ModelFiles, ModelScene};
use crate::settings::{IconQuality, IconRenderConfig, IconSettings};

/// Draws icons one at a time through a running renderer, in a hidden viewport of its own that is detached on drop.
///
/// The renderer's other viewports keep drawing meanwhile.
pub struct IconRenderer {
  queue: RenderQueue,
  world: Arc<Mutex<World>>,
  viewport: RenderViewportId,
  sink: IconRendererSink,
  /// Lock held while an icon is drawn, shared by every icon renderer of the host.
  turn: Arc<Mutex<()>>,
}

impl IconRenderer {
  /// Longest silence of the renderer before an icon is given up. The first icon waits for every pipeline to compile,
  /// which takes tens of seconds on a driver without a cache.
  const STALL: Duration = Duration::from_secs(180);

  /// Attaches `viewport`, an id the host uses nowhere else, to the renderer behind `queue` and to the `world` it draws.
  ///
  /// Sound is heard from the viewport that was last shown a level unless the host names a listener
  /// (`World::set_listener`), so a host that plays sound must name one.
  pub fn attach(queue: RenderQueue, world: Arc<Mutex<World>>, viewport: RenderViewportId) -> Self {
    let sink: IconRendererSink = IconRendererSink::default();

    // A window size of zero, so only captures are drawn.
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

  /// Sets the lock shared by every place of the host that draws icons, because a renderer refuses a second capture
  /// while one runs.
  #[must_use]
  pub fn with_turn(mut self, turn: Arc<Mutex<()>>) -> Self {
    self.turn = turn;

    self
  }

  /// Draws the icon of `model` over `cells`, waits for it, and removes the model from the GPU.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when nothing of the model shows in this view, and any other error when the renderer
  /// cannot draw, whatever the model.
  pub fn render(&mut self, model: &IconModel, settings: &IconSettings, cells: ItemCells) -> XrfResult<RgbaImage> {
    let scene: ModelScene = ModelScene::new(Arc::clone(model.get_scene()), Arc::clone(model.get_vfs()), 0.0)
      .with_texture_quality(settings.quality.texture_quality);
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

    let icon: XrfResult<RgbaImage> = IconPicture::receive(&heard, Self::STALL, || self.sink.get_failure());

    self.lock_world().show_level(self.viewport, None);

    icon
  }

  /// Reads the model of `item` from `files` and draws its icon with the settings of `render` at `quality`.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::render`], and an error when the model cannot be read.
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
