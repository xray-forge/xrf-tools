use xrf_dlss::DlssUpscaler;

use crate::feature::image::resolve::dlss::ngx_evaluation::NgxEvaluation;
use crate::frame::targets::frame_texture::FrameTexture;

/// DLSS upscaler of a view with its output.
pub(crate) struct DlssResolve {
  pub upscaler: DlssUpscaler,
  /// Output frame at the viewport's size.
  pub output: FrameTexture,
  /// Whether the next frame discards the history.
  pub is_reset: bool,
  pub evaluation: NgxEvaluation,
}

impl DlssResolve {
  /// Format of the upscaled frame: colour in the scene's range, usable as storage.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  /// Creates the output of an NGX feature, `size` pixels, already cleared.
  ///
  /// NGX writes it outside wgpu, which would otherwise consider it unwritten and clear it after NGX's first write,
  /// showing a black first frame.
  pub(crate) fn create_output(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    size: (u32, u32),
  ) -> FrameTexture {
    let output: FrameTexture = FrameTexture::new(
      device,
      label,
      size,
      Self::FORMAT,
      wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::RENDER_ATTACHMENT,
    );
    let mut encoder: wgpu::CommandEncoder =
      device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) });

    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some(label),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &output.view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
          store: wgpu::StoreOp::Store,
        },
      })],
      ..Default::default()
    });
    queue.submit([encoder.finish()]);

    output
  }
}
