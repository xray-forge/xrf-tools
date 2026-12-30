use xrf_renderer_contract::{CameraView, RenderAntialiasing, RenderRect, RenderSceneId};

use super::RenderThread;
use crate::capture::capture_job::CaptureJob;
use crate::feature::image::resolve::resolve_feature::ResolveFeature;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::texture::streaming::texture_streaming_request::TextureStreamingRequest;
use crate::scene::texture::streaming::texture_streaming_view::TextureStreamingView;
use crate::scene::texture::texture_upload_pace::TextureUploadPace;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::view::scene_view::SceneView;
use crate::viewport::render_viewport::RenderViewport;

impl RenderThread {
  /// Passes the settings' texture quality and streaming to the texture cache, once they change or a GPU starts.
  pub(super) fn apply_texture_quality(&mut self) {
    if let Some(RunningGpu { gpu, .. }) = &mut self.running {
      gpu
        .textures
        .set_quality(self.settings.texture_quality, self.settings.is_texture_streaming);
    }
  }

  /// Has the streamer choose the mips the views of every shown level need. A level not shown yet has the least.
  ///
  /// A viewport counts while its window is hidden, so showing it loads nothing.
  pub(super) fn stream_textures(&mut self) {
    let Some(RunningGpu { gpu, .. }) = &mut self.running else {
      return;
    };

    xrf_profiler::scope!("stream textures");

    let most: u32 = gpu.context.device.limits().max_texture_dimension_2d;
    let GpuState {
      textures,
      texture_streamer,
      ..
    } = gpu;

    let mut requests: Vec<TextureStreamingRequest<'_>> = Vec::new();

    for viewport in self.viewports.values() {
      let Some(id) = viewport.get_shown_scene() else {
        continue;
      };
      // A scene without sectors, such as an object's picture, has nothing streamed.
      let Some(scene) = self
        .scenes
        .get(&id)
        .filter(|scene| scene.level.statics.count_sectors() > 0)
      else {
        continue;
      };
      let views = Self::get_streaming_view(viewport, most)
        .into_iter()
        .chain(Self::get_captured_streaming_view(viewport, id, most));

      match requests.iter_mut().find(|request| request.scene == id) {
        Some(request) => request.views.extend(views),
        None => requests.push(TextureStreamingRequest {
          scene: id,
          statics: &scene.level.statics,
          views: views.collect(),
        }),
      }
    }

    texture_streamer.update(textures, &self.workers, requests);
  }

  /// Returns the pace of this frame's texture uploads: unlimited while a level loads or is captured.
  ///
  /// An object's picture, such as an item's drawn during play, changes nothing.
  pub(super) fn get_texture_pace(&self) -> TextureUploadPace {
    let is_loading: bool = self
      .scenes
      .values()
      .map(|scene| &scene.level)
      .any(LevelScene::is_loading);

    let is_level_captured: bool = self
      .viewports
      .values()
      .filter_map(RenderViewport::get_capture)
      .any(|capture| !capture.is_of_object());

    if is_loading || is_level_captured {
      TextureUploadPace::Loading
    } else {
      TextureUploadPace::Play
    }
  }

  /// Returns the view a viewport shows its scene through, or `None` before it is laid out.
  fn get_streaming_view(viewport: &RenderViewport, most: u32) -> Option<TextureStreamingView> {
    let rect: RenderRect = viewport.get_layout()?.rect;
    let (_, drawn): (_, RenderRect) = Self::get_scene_sizes(viewport.get_options(), &rect, most);
    let bias: f32 = viewport.get_shown_view().map_or(0.0, SceneView::get_texture_bias);

    Some(TextureStreamingView::new(
      &Self::get_camera_view(viewport, &rect),
      drawn.height,
      bias,
    ))
  }

  /// Returns the view of the shot a viewport's capture of `scene` draws, or `None` without one.
  ///
  /// Its mip bias is known only once it is drawn, so it is taken as the sharpest.
  fn get_captured_streaming_view(
    viewport: &RenderViewport,
    scene: RenderSceneId,
    most: u32,
  ) -> Option<TextureStreamingView> {
    let capture: &CaptureJob = viewport.get_capture().filter(|capture| capture.get_scene() == scene)?;
    let shot = capture.get_drawn_shot()?;
    let camera: CameraView = shot.get_view();
    let (width, height): (u32, u32) = shot.get_drawn_size();
    let rect: RenderRect = RenderRect {
      x: 0,
      y: 0,
      width,
      height,
    };
    let (resolved, drawn): ((u32, u32), RenderRect) =
      Self::get_scene_sizes(&shot.apply_look(viewport.get_options()), &rect, most);
    let bias: f32 = ResolveFeature::get_bias(
      Some(RenderAntialiasing::Dlss),
      resolved.0 as f32 / drawn.width.max(1) as f32,
    );

    Some(TextureStreamingView::new(&camera, drawn.height, bias))
  }
}
