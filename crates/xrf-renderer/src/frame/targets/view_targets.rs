use xrf_renderer_core::{FrameGraph, GraphColorAttachment};

use crate::frame::targets::frame_texture::FrameTexture;
use crate::frame::targets::previous_frame::PreviousFrame;
use crate::frame::targets::view_target_handles::ViewTargetHandles;

/// One viewport's G-buffer, depth, light and scene, sized to its rectangle and made again when that changes; the
/// targets each frame writes afresh (the ambient occlusion, the haze, the distortion, the high part and the bloom) are
/// its graph's, their formats and sizes here.
pub(crate) struct ViewTargets {
  pub width: u32,
  pub height: u32,
  /// Albedo, then gloss.
  pub albedo: wgpu::TextureView,
  /// The view space normal, octahedral.
  pub normal: wgpu::TextureView,
  /// Hemisphere, sun, material slice.
  pub material: wgpu::TextureView,
  /// How far each surface's point moved on the screen since the last frame: texture coordinates, now less then, `y`
  /// down; zero where nothing was drawn.
  pub motion: wgpu::TextureView,
  /// How far the surface drawn sinks below its relief's top where the parallax occlusion marches it, from nought at the
  /// top to one at its deepest, nought where nothing marches, which the wet pass fills with water first; and how far
  /// below the top water must stand for its reflection to meet the relief, from one, nought where nothing marches.
  pub relief: wgpu::TextureView,
  /// Reversed: one at the near plane, zero where nothing was drawn.
  pub depth: wgpu::TextureView,
  /// What the lights accumulate: diffuse in colour, specular in alpha.
  pub light: wgpu::TextureView,
  /// The scene combine finished: tonemapped, or linear light where the window pass tonemaps it.
  pub scene: wgpu::TextureView,
  /// The last frame's scene and depth, while a pass of the view reads them.
  pub previous: Option<PreviousFrame>,
}

impl ViewTargets {
  pub(crate) const ALBEDO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  pub(crate) const NORMAL: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
  pub(crate) const MATERIAL: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  pub(crate) const MOTION: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
  pub(crate) const RELIEF: wgpu::TextureFormat = wgpu::TextureFormat::Rg8Unorm;
  pub(crate) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
  pub(crate) const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const SCENE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const OCCLUSION: wgpu::TextureFormat = wgpu::TextureFormat::Rg32Float;
  pub(crate) const HAZE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const DISTORTION: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// The colour a helper marks a spawned model's pixels in, sRGB, with one in alpha where it marks them; made for a
  /// frame only while a model is marked.
  pub(crate) const MARKS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// Eight bits a channel, as the engine's `A8R8G8B8` targets, so each stage of the bloom clamps to one as there.
  pub(crate) const HIGH: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  pub(crate) const BLOOM: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// `BLOOM_size_X` and `BLOOM_size_Y`, whatever the frame's size.
  pub(crate) const BLOOM_SIZE: (u32, u32) = (256, 256);
  /// What the distortion target holds where nothing distorts it, `(127, 127, 0, 127)` as the engine clears it.
  pub(crate) const NEUTRAL_DISTORTION: f64 = 127.0 / 255.0;
  /// The distortion target cleared to nothing distorting, as each frame starts it.
  pub(crate) const DISTORTION_CLEAR: wgpu::Color = wgpu::Color {
    r: Self::NEUTRAL_DISTORTION,
    g: Self::NEUTRAL_DISTORTION,
    b: 0.0,
    a: Self::NEUTRAL_DISTORTION,
  };
  /// Texels the haze map holds across, one a bearing, and down, one a height, as `shaders/frame/sky_haze.wgsl` says.
  pub(crate) const HAZE_SIZE: (u32, u32) = (64, 32);

  /// Clears the frame's distortion target to nothing distorting, before anything draws into it.
  pub(crate) fn add_distortion_clear(graph: &mut FrameGraph<'_>, handles: ViewTargetHandles) {
    graph
      .add_raster_pass("distortion clear")
      .color(GraphColorAttachment::new(
        handles.distortion,
        wgpu::LoadOp::Clear(Self::DISTORTION_CLEAR),
      ))
      .record(|_| {});
  }

  /// The G-buffer's colour targets in the order a G-buffer pass holds them and its draws write them: albedo, normal,
  /// material, motion and relief, the relief left unwritten.
  pub(crate) fn get_gbuffer_targets() -> [Option<wgpu::ColorTargetState>; 5] {
    Self::get_gbuffer_targets_writing(wgpu::ColorWrites::empty())
  }

  /// The same for draws that march the relief, which they write.
  pub(crate) fn get_marching_gbuffer_targets() -> [Option<wgpu::ColorTargetState>; 5] {
    Self::get_gbuffer_targets_writing(wgpu::ColorWrites::ALL)
  }

  /// The G-buffer's colour targets, the relief written as `relief_writes` asks.
  fn get_gbuffer_targets_writing(relief_writes: wgpu::ColorWrites) -> [Option<wgpu::ColorTargetState>; 5] {
    [
      Some(Self::ALBEDO.into()),
      Some(Self::NORMAL.into()),
      Some(Self::MATERIAL.into()),
      Some(Self::MOTION.into()),
      Some(wgpu::ColorTargetState {
        format: Self::RELIEF,
        blend: None,
        write_mask: relief_writes,
      }),
    ]
  }

  /// A depth target of the view's, one of the two it draws into in turn (`PreviousFrame`), which the water copies.
  pub(crate) fn create_depth(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    FrameTexture::new(device, "depth", size, Self::DEPTH, wgpu::TextureUsages::COPY_SRC).view
  }

  /// A scene target of the view's, one of the two it draws into in turn (`PreviousFrame`).
  pub(crate) fn create_scene(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    let copied: wgpu::TextureUsages = wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST;

    FrameTexture::new(device, "scene", size, Self::SCENE, copied).view
  }

  pub(crate) fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
    let size: (u32, u32) = (width, height);
    let create_with = |label: &str, format: wgpu::TextureFormat, usage: wgpu::TextureUsages| -> wgpu::TextureView {
      FrameTexture::new(device, label, size, format, usage).view
    };
    let create = |label: &str, format: wgpu::TextureFormat| -> wgpu::TextureView {
      create_with(label, format, wgpu::TextureUsages::empty())
    };

    Self {
      width,
      height,
      albedo: create("albedo", Self::ALBEDO),
      normal: create("normal", Self::NORMAL),
      // Copied out with a sequence's frames, for the G-buffer flags its alpha holds.
      material: create_with("material", Self::MATERIAL, wgpu::TextureUsages::COPY_SRC),
      motion: create("motion", Self::MOTION),
      relief: create("relief", Self::RELIEF),
      depth: Self::create_depth(device, size),
      light: create("light", Self::LIGHT),
      scene: Self::create_scene(device, size),
      previous: None,
    }
  }

  /// Keeps the frame before from here on where a pass of the view reads it (`is_read`), holding none yet where it kept
  /// none, and lets it go otherwise.
  pub(crate) fn fit_previous(&mut self, device: &wgpu::Device, is_read: bool) {
    if !is_read {
      self.previous = None;
    } else if self.previous.is_none() {
      self.previous = Some(PreviousFrame::new(device, (self.width, self.height)));
    }
  }

  /// Whether it holds the frame before for a pass to read.
  pub(crate) fn has_previous(&self) -> bool {
    self.previous.as_ref().is_some_and(|previous| previous.is_valid)
  }

  /// Leaves the next frame nothing of this one to read, as across a cut.
  pub(crate) fn invalidate_previous(&mut self) {
    if let Some(previous) = &mut self.previous {
      previous.is_valid = false;
    }
  }

  /// Ends a frame that was submitted: the scene and depth it drew into become the frame before, where one is kept, and
  /// the ones that held it are drawn into next.
  pub(crate) fn end_frame(&mut self) {
    if let Some(previous) = &mut self.previous {
      std::mem::swap(&mut self.scene, &mut previous.scene);
      std::mem::swap(&mut self.depth, &mut previous.depth);
      previous.is_valid = true;
    }
  }

  pub(crate) fn is_sized(&self, width: u32, height: u32) -> bool {
    self.width == width && self.height == height
  }
}
