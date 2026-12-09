use xrf_error::XrfResult;
use xrf_renderer_core::{PipelineMap, RenderPipelineDescription, VertexLayout};

use crate::contract::ui_overlay::render_ui_overlay::RenderUiOverlay;
use crate::contract::ui_overlay::render_ui_overlay_vertex::RenderUiOverlayVertex;
use crate::frame::frame_encoder::FrameEncoder;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::viewport::ui_overlay::ui_overlay_draw::UiOverlayDraw;
use crate::viewport::ui_overlay::ui_overlay_gpu::UiOverlayGpu;
use crate::viewport::ui_overlay::ui_overlay_image::UiOverlayImage;
use crate::viewport::ui_overlay::ui_overlay_region::UiOverlayRegion;
use crate::viewport::ui_overlay::ui_overlay_texture::UiOverlayTexture;
use crate::viewport::ui_overlay::viewport_ui_overlay::ViewportUiOverlay;

/// Draws a window's UI overlay (a native host's interface) over everything at the end of its raster pass: clipped,
/// textured, coloured triangles in device pixels, blended premultiplied. Included in the window's `Capture`, not a
/// viewport's `Screenshot`.
pub(crate) struct UiOverlayPass {
  layout: wgpu::BindGroupLayout,
  linear: wgpu::Sampler,
  nearest: wgpu::Sampler,
  /// Pipeline per window format, built on first use.
  pipelines: PipelineMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
}

impl UiOverlayPass {
  /// Byte size of the window size immediate the vertex stage reads.
  const IMMEDIATE_SIZE: u32 = size_of::<[f32; 2]>() as u32;

  pub(crate) fn new(source: PipelineSource<'_>) -> Self {
    let device: &wgpu::Device = source.device;
    let layout: wgpu::BindGroupLayout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("ui_overlay"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 1,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          count: None,
        },
      ],
    });
    let sampler = |filter: wgpu::FilterMode| {
      device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("ui_overlay"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: filter,
        min_filter: filter,
        ..Default::default()
      })
    };

    Self {
      linear: sampler(wgpu::FilterMode::Linear),
      nearest: sampler(wgpu::FilterMode::Nearest),
      layout,
      pipelines: PipelineMap::new(source.cache),
    }
  }

  /// Rebuilds pipelines from a reloaded library; a broken edit keeps the last good ones.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, |format| {
      Self::create_pipeline(source, &self.layout, format)
    }) {
      log::error!("Layer shader rejected, drawing with the last one: {error}");
    }
  }

  /// Syncs a viewport UI overlay's GPU state: writes changed texture regions, recreates textures whose size or sampling
  /// changed, frees released ones, and uploads the latest UI overlay. Builds the pipeline for `format` if needed.
  ///
  /// # Errors
  ///
  /// Returns an error when the shader fails to compose or compile.
  pub(crate) fn prepare(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: &mut FrameEncoder,
    source: PipelineSource<'_>,
    format: wgpu::TextureFormat,
    ui_overlay: &mut ViewportUiOverlay,
  ) -> XrfResult {
    for (id, region) in std::mem::take(&mut ui_overlay.changed) {
      let Some(image) = ui_overlay.images.get(&id) else {
        ui_overlay.gpu.textures.remove(&id);
        continue;
      };
      let is_made: bool = ui_overlay.gpu.textures.get(&id).is_some_and(|texture| {
        texture.width == image.width && texture.height == image.height && texture.is_nearest == image.is_nearest
      });
      let region: UiOverlayRegion = if is_made {
        region
      } else {
        ui_overlay.gpu.textures.insert(id, self.create_texture(device, image));

        UiOverlayRegion::new(0, 0, image.width, image.height)
      };

      if let Some(texture) = ui_overlay.gpu.textures.get(&id) {
        Self::write_texture(queue, texture, image, region);
      }
    }

    if std::mem::take(&mut ui_overlay.is_ui_overlay_changed) {
      Self::upload(device, encoder, &mut ui_overlay.gpu, &ui_overlay.ui_overlay);
    }

    if !ui_overlay.is_drawn() {
      return Ok(());
    }

    self
      .pipelines
      .prepare(format, |format| Self::create_pipeline(source, &self.layout, format))
  }

  /// Draws a viewport's UI overlay over a `width` × `height` device-pixel window, each mesh clipped to its rectangle
  /// and the window.
  pub(crate) fn draw(
    &self,
    pass: &mut wgpu::RenderPass<'_>,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    ui_overlay: &ViewportUiOverlay,
  ) {
    let gpu: &UiOverlayGpu = &ui_overlay.gpu;
    let (Some(pipeline), Some(vertices), Some(indices)) = (self.pipelines.get(&format), &gpu.vertices, &gpu.indices)
    else {
      return;
    };

    pass.set_pipeline(pipeline);
    pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
    pass.set_immediates(0, bytemuck::bytes_of(&[width as f32, height as f32]));
    pass.set_vertex_buffer(0, vertices.slice(..));
    pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);

    for draw in &gpu.draws {
      let (Some(texture), Some(clip)) = (gpu.textures.get(&draw.texture), draw.clip.clip(width, height)) else {
        continue;
      };

      pass.set_scissor_rect(clip.x.cast_unsigned(), clip.y.cast_unsigned(), clip.width, clip.height);
      pass.set_bind_group(0, &texture.bind_group, &[]);
      pass.draw_indexed(draw.indices.clone(), draw.base_vertex, 0..1);
    }
  }

  /// Writes `region` of `image` into its texture, reading the image rows in place.
  fn write_texture(queue: &wgpu::Queue, texture: &UiOverlayTexture, image: &UiOverlayImage, region: UiOverlayRegion) {
    if region.is_empty() {
      return;
    }

    queue.write_texture(
      wgpu::TexelCopyTextureInfo {
        texture: &texture.texture,
        mip_level: 0,
        origin: wgpu::Origin3d {
          x: region.left,
          y: region.top,
          z: 0,
        },
        aspect: wgpu::TextureAspect::All,
      },
      &image.pixels,
      wgpu::TexelCopyBufferLayout {
        offset: (u64::from(region.top) * u64::from(image.width) + u64::from(region.left)) * 4,
        bytes_per_row: Some(image.width * 4),
        rows_per_image: Some(region.get_height()),
      },
      wgpu::Extent3d {
        width: region.get_width(),
        height: region.get_height(),
        depth_or_array_layers: 1,
      },
    );
  }

  fn create_texture(&self, device: &wgpu::Device, image: &UiOverlayImage) -> UiOverlayTexture {
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("ui_overlay"),
      size: wgpu::Extent3d {
        width: image.width,
        height: image.height,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      // Display encoded values sampled as written, as the swapchain shows them.
      format: wgpu::TextureFormat::Rgba8Unorm,
      usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let view: wgpu::TextureView = texture.create_view(&Default::default());
    let bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("ui_overlay"),
      layout: &self.layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::TextureView(&view),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::Sampler(if image.is_nearest { &self.nearest } else { &self.linear }),
        },
      ],
    });

    UiOverlayTexture {
      texture,
      bind_group,
      width: image.width,
      height: image.height,
      is_nearest: image.is_nearest,
    }
  }

  /// Uploads `sent`'s meshes into the UI overlay buffers back to back, growing buffers that are too small.
  fn upload(device: &wgpu::Device, encoder: &mut FrameEncoder, ui_overlay: &mut UiOverlayGpu, sent: &RenderUiOverlay) {
    let mut vertices: Vec<RenderUiOverlayVertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    ui_overlay.draws.clear();

    for mesh in &sent.meshes {
      if mesh.indices.is_empty() || mesh.vertices.is_empty() {
        continue;
      }

      let (Ok(first), Ok(count), Ok(base_vertex)) = (
        u32::try_from(indices.len()),
        u32::try_from(mesh.indices.len()),
        i32::try_from(vertices.len()),
      ) else {
        break;
      };

      ui_overlay.draws.push(UiOverlayDraw {
        clip: mesh.clip,
        texture: mesh.texture,
        indices: first..first + count,
        base_vertex,
      });
      vertices.extend_from_slice(&mesh.vertices);
      indices.extend_from_slice(&mesh.indices);
    }

    if ui_overlay.draws.is_empty() {
      return;
    }

    Self::write(
      device,
      encoder,
      &mut ui_overlay.vertices,
      wgpu::BufferUsages::VERTEX,
      bytemuck::cast_slice(&vertices),
    );
    Self::write(
      device,
      encoder,
      &mut ui_overlay.indices,
      wgpu::BufferUsages::INDEX,
      bytemuck::cast_slice(&indices),
    );
  }

  /// Writes `bytes` at the start of `buffer`, recreating it at twice their size when too small.
  fn write(
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    buffer: &mut Option<wgpu::Buffer>,
    usage: wgpu::BufferUsages,
    bytes: &[u8],
  ) {
    let size: u64 = bytes.len() as u64;

    if buffer.as_ref().is_none_or(|buffer| buffer.size() < size) {
      *buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ui_overlay"),
        size: (size * 2).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      }));
    }

    if let Some(buffer) = buffer {
      encoder.write_buffer(buffer, 0, bytes);
    }
  }

  fn create_pipeline(
    source: PipelineSource<'_>,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
  ) -> XrfResult<wgpu::RenderPipeline> {
    source.get_render_pipeline(
      &RenderPipelineDescription::new("frame/ui_overlay", "frame/ui_overlay", "vs_ui_overlay")
        .with_fragment("fs_ui_overlay")
        .with_bind_group_layouts(&[Some(layout)])
        .with_immediate_size(Self::IMMEDIATE_SIZE)
        .with_vertex_layout(VertexLayout::new(
          size_of::<RenderUiOverlayVertex>() as u64,
          wgpu::VertexStepMode::Vertex,
          &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4],
        ))
        .with_target(wgpu::ColorTargetState {
          format,
          blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
          write_mask: wgpu::ColorWrites::ALL,
        }),
    )
  }
}
