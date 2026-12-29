use xrf_renderer_core::{FrameGraph, GraphColorAttachment};

use crate::context::gpu_requirements::SCENE_FORMAT;
use crate::frame::targets::frame_texture::FrameTexture;
use crate::frame::targets::previous_frame::PreviousFrame;
use crate::frame::targets::view_target_handles::ViewTargetHandles;

/// G-buffer, depth, light and scene of a viewport, recreated when its size changes.
///
/// The per-frame targets (ambient occlusion, haze, distortion, high light and bloom) belong to the frame graph; only
/// their formats and sizes are defined here.
pub(crate) struct ViewTargets {
  pub width: u32,
  pub height: u32,
  /// Albedo, with gloss in alpha.
  pub albedo: wgpu::TextureView,
  /// View space normal, octahedral.
  pub normal: wgpu::TextureView,
  /// Hemisphere light, sun and material slice, with the G-buffer flags in alpha.
  pub material: wgpu::TextureView,
  /// Screen motion of each surface point since the previous frame, as the current minus the previous texture
  /// coordinates with `y` down; zero where nothing was drawn.
  pub motion: wgpu::TextureView,
  /// Parallax relief as two depths, both zero where no relief is marched.
  ///
  /// The first is how far the surface lies below the relief's top, from zero at the top to one at the deepest point;
  /// the wet pass fills the deepest parts with water first. The second is how far below the top water must stand for
  /// its reflection to meet the relief, starting from one.
  pub relief: wgpu::TextureView,
  /// Reversed depth: one at the near plane, zero where nothing was drawn.
  pub depth: wgpu::TextureView,
  /// Accumulated light: diffuse in colour, specular in alpha.
  pub light: wgpu::TextureView,
  /// Scene after combine: tonemapped, or linear light when the window pass does the tonemapping.
  pub scene: wgpu::TextureView,
  /// Previous frame's scene and depth, kept while a pass of the view reads them.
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
  pub(crate) const SCENE: wgpu::TextureFormat = SCENE_FORMAT;
  pub(crate) const OCCLUSION: wgpu::TextureFormat = wgpu::TextureFormat::Rg32Float;
  pub(crate) const HAZE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const DISTORTION: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// Format of the marks a helper draws over a spawned model: an sRGB colour, with one in alpha where a pixel is
  /// marked. The target exists only in frames where a model is marked.
  pub(crate) const MARKS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// Eight bits a channel like the engine's `A8R8G8B8` targets, so each bloom stage clamps to one as it does there.
  pub(crate) const HIGH: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  pub(crate) const BLOOM: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// Bloom target size, the engine's `BLOOM_size_X` and `BLOOM_size_Y`, independent of the frame's size.
  pub(crate) const BLOOM_SIZE: (u32, u32) = (256, 256);
  /// Channel value of an undistorted texel; the engine clears the target to `(127, 127, 0, 127)`.
  pub(crate) const NEUTRAL_DISTORTION: f64 = 127.0 / 255.0;
  /// Clear colour of the distortion target, which means no distortion.
  pub(crate) const DISTORTION_CLEAR: wgpu::Color = wgpu::Color {
    r: Self::NEUTRAL_DISTORTION,
    g: Self::NEUTRAL_DISTORTION,
    b: 0.0,
    a: Self::NEUTRAL_DISTORTION,
  };
  /// Size of the haze map in texels: columns are bearings and rows are heights, as in `shaders/frame/sky_haze.wgsl`.
  pub(crate) const HAZE_SIZE: (u32, u32) = (64, 32);

  /// Adds a pass that clears the distortion target to no distortion; it must run before anything draws into the target.
  pub(crate) fn add_distortion_clear(graph: &mut FrameGraph<'_>, handles: ViewTargetHandles) {
    graph
      .add_raster_pass("distortion clear")
      .color(GraphColorAttachment::new(
        handles.distortion,
        wgpu::LoadOp::Clear(Self::DISTORTION_CLEAR),
      ))
      .record(|_| {});
  }

  /// Returns the G-buffer's colour targets in attachment order (albedo, normal, material, motion, relief), with relief
  /// writes masked off.
  pub(crate) fn get_gbuffer_targets() -> [Option<wgpu::ColorTargetState>; 5] {
    Self::get_gbuffer_targets_writing(wgpu::ColorWrites::empty())
  }

  /// Returns the same targets with relief writes on, for draws that march the relief.
  pub(crate) fn get_marching_gbuffer_targets() -> [Option<wgpu::ColorTargetState>; 5] {
    Self::get_gbuffer_targets_writing(wgpu::ColorWrites::ALL)
  }

  /// Returns the G-buffer's colour targets with `relief_writes` as the relief's write mask.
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

  /// Creates one of the view's two depth targets, swapped each frame with `PreviousFrame`; the water copies from it.
  pub(crate) fn create_depth(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    FrameTexture::new(device, "depth", size, Self::DEPTH, wgpu::TextureUsages::COPY_SRC).view
  }

  /// Creates one of the view's two scene targets, swapped each frame with `PreviousFrame`. Layers are laid over it in
  /// place (`DisplayBlendFeature`).
  pub(crate) fn create_scene(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    let usage: wgpu::TextureUsages =
      wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::STORAGE_BINDING;

    FrameTexture::new(device, "scene", size, Self::SCENE, usage).view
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
      // Copied out with a sequence's frames for the G-buffer flags in its alpha.
      material: create_with("material", Self::MATERIAL, wgpu::TextureUsages::COPY_SRC),
      motion: create("motion", Self::MOTION),
      relief: create("relief", Self::RELIEF),
      depth: Self::create_depth(device, size),
      light: create("light", Self::LIGHT),
      scene: Self::create_scene(device, size),
      previous: None,
    }
  }

  /// Starts keeping the previous frame when `is_read` is set, at first without a frame in it, and drops it otherwise.
  pub(crate) fn fit_previous(&mut self, device: &wgpu::Device, is_read: bool) {
    if !is_read {
      self.previous = None;
    } else if self.previous.is_none() {
      self.previous = Some(PreviousFrame::new(device, (self.width, self.height)));
    }
  }

  /// Returns whether a previous frame is available to read.
  pub(crate) fn has_previous(&self) -> bool {
    self.previous.as_ref().is_some_and(|previous| previous.is_valid)
  }

  /// Discards the previous frame, as after a camera cut.
  pub(crate) fn invalidate_previous(&mut self) {
    if let Some(previous) = &mut self.previous {
      previous.is_valid = false;
    }
  }

  /// Ends a submitted frame, swapping its scene and depth with the previous frame's when those are kept.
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
