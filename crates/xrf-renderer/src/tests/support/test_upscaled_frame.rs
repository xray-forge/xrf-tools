use std::f32::consts::TAU;

use xrf_math::glam::{Mat4, Vec2, Vec3};
use xrf_renderer_contract::CameraView;

use crate::context::gpu_context::GpuContext;
use crate::feature::image::resolve::temporal_jitter::TemporalJitter;
use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::targets::view_targets::ViewTargets;
use crate::tests::support::test_half::{decode_half, encode_half};
use crate::tests::support::test_readback::read_mapped;

/// Small square frame of linear light for an upscaler to resolve, its scene sampled each frame at the jitter as a drawn
/// one is.
pub(crate) struct TestUpscaledFrame {
  pub context: GpuContext,
  pub targets: ViewTargets,
  pub view: CameraView,
  /// Texels a side.
  pub size: u32,
  /// Grey of the scene at a place in drawn texels.
  pub scene: Box<dyn Fn(Vec2) -> f32>,
  jitter: TemporalJitter,
}

impl TestUpscaledFrame {
  /// Display texels a side, whose rows of 4 or 8 byte texels meet the alignment of a readback.
  pub(crate) const DISPLAY: u32 = 192;
  /// Texels a side that `DISPLAY` upscales 1.5 times.
  pub(crate) const QUALITY: u32 = Self::DISPLAY * 2 / 3;
  /// Texels a side that `DISPLAY` upscales twice.
  pub(crate) const PERFORMANCE: u32 = Self::DISPLAY / 2;
  /// Texels a side that `DISPLAY` upscales three times.
  pub(crate) const ULTRA_PERFORMANCE: u32 = Self::DISPLAY / 3;
  pub(crate) const UPSCALED: [u32; 3] = [Self::QUALITY, Self::PERFORMANCE, Self::ULTRA_PERFORMANCE];
  const NEAR: f32 = 0.2;
  const FAR: f32 = 1000.0;
  const WAVE_MIDDLE: f32 = 0.4;
  const WAVE_HEIGHT: f32 = 0.2;

  pub(crate) fn new(context: GpuContext, size: u32, scene: impl Fn(Vec2) -> f32 + 'static) -> Self {
    Self {
      targets: ViewTargets::new(&context.device, size, size),
      view: CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, Self::NEAR, Self::FAR),
      size,
      scene: Box::new(scene),
      jitter: TemporalJitter::default(),
      context,
    }
  }

  /// Returns a wave too fine for one upscaled frame to hold, a scene to resolve.
  pub(crate) fn get_fine_wave(at: Vec2) -> f32 {
    Self::WAVE_MIDDLE + Self::WAVE_HEIGHT * (at.x * TAU / 2.4).sin()
  }

  /// Returns the share of the fine wave's contrast a resolved image kept.
  pub(crate) fn get_wave_contrast(image: &[f32]) -> f32 {
    let variance: f32 = image.iter().map(|grey| (grey - Self::WAVE_MIDDLE).powi(2)).sum::<f32>() / image.len() as f32;

    // A wave's own variance is half the square of its height.
    (variance * 2.0).sqrt() / Self::WAVE_HEIGHT
  }

  /// Returns the display's texels per drawn texel along a side.
  pub(crate) fn get_ratio(&self) -> f32 {
    Self::DISPLAY as f32 / self.size as f32
  }

  /// Draws the scene, all of it opaque, at the next jitter, which it returns.
  pub(crate) fn draw_scene(&mut self) -> Vec2 {
    let jitter: Vec2 = self.jitter.next(self.get_ratio());
    let mut texels: Vec<[u16; 4]> = Vec::new();

    for y in 0..self.size {
      for x in 0..self.size {
        let half: u16 = encode_half((self.scene)(Vec2::new(x as f32, y as f32) + 0.5 + jitter));

        texels.push([half, half, half, encode_half(1.0)]);
      }
    }

    let texture: &wgpu::Texture = self.targets.scene.texture();

    self.context.queue.write_texture(
      texture.as_image_copy(),
      bytemuck::cast_slice(&texels),
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(self.size * 8),
        rows_per_image: Some(self.size),
      },
      texture.size(),
    );

    jitter
  }

  /// Puts the whole frame at a distance in metres, moving sideways by 4K pixels a frame.
  pub(crate) fn write_surface(&self, distance: f32, velocity: f32) {
    let mut encoder: wgpu::CommandEncoder = self.context.device.create_command_encoder(&Default::default());

    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("test surface"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &self.targets.motion,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(wgpu::Color {
            r: f64::from(velocity / 3840.0),
            ..wgpu::Color::TRANSPARENT
          }),
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &self.targets.depth,
        depth_ops: Some(wgpu::Operations {
          // Reversed depth.
          load: wgpu::LoadOp::Clear(Self::NEAR * (Self::FAR - distance) / (distance * (Self::FAR - Self::NEAR))),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      ..Default::default()
    });
    self.context.queue.submit([encoder.finish()]);
  }

  /// Returns the greys of a half-float texture of the display's size, row by row.
  pub(crate) fn read_greys(&self, texture: &wgpu::Texture) -> Vec<f32> {
    self
      .read_texture(texture)
      .as_chunks::<8>()
      .0
      .iter()
      .map(|texel| decode_half(u16::from_le_bytes([texel[0], texel[1]])))
      .collect()
  }

  /// Returns the bytes of a texture of the display's size.
  pub(crate) fn read_texture(&self, texture: &wgpu::Texture) -> Vec<u8> {
    let device: &wgpu::Device = &self.context.device;
    let row: u32 = Self::DISPLAY * texture.format().block_copy_size(None).unwrap();
    let readback: wgpu::Buffer =
      GpuReadback::create_buffer(device, "upscaled frame readback", u64::from(row * Self::DISPLAY));
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

    encoder.copy_texture_to_buffer(
      texture.as_image_copy(),
      wgpu::TexelCopyBufferInfo {
        buffer: &readback,
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(row),
          rows_per_image: Some(Self::DISPLAY),
        },
      },
      texture.size(),
    );
    self.context.queue.submit([encoder.finish()]);

    read_mapped(device, &readback)
  }
}
