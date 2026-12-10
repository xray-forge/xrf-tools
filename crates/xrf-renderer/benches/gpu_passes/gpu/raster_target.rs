use crate::gpu::gpu_pass_timer::GpuPassTimer;

/// What a timed render pass draws into: the colours it writes and a depth, as many as the pass has, all of one size and
/// cleared to nothing as each pass begins.
pub(crate) struct RasterTarget {
  colors: Vec<wgpu::Texture>,
  depth: Option<wgpu::Texture>,
}

impl RasterTarget {
  /// Texels across and down a frame.
  pub(crate) const FRAME: [u32; 2] = [2560, 1440];

  pub(crate) const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

  /// A frame's colour over its depth.
  pub(crate) fn new(timer: &GpuPassTimer) -> Self {
    Self {
      colors: vec![Self::create(timer, "timed colour", Self::FRAME, Self::COLOR)],
      depth: Some(Self::create(timer, "timed depth", Self::FRAME, Self::DEPTH)),
    }
  }

  /// A frame's colours alone, one of each of the `formats`, the first of which its cover is told by.
  pub(crate) fn new_colors(timer: &GpuPassTimer, formats: &[wgpu::TextureFormat]) -> Self {
    Self {
      colors: formats
        .iter()
        .map(|format| Self::create(timer, "timed colour", Self::FRAME, *format))
        .collect(),
      depth: None,
    }
  }

  /// A depth alone, `size` texels across and down.
  pub(crate) fn new_depth(timer: &GpuPassTimer, size: [u32; 2]) -> Self {
    Self {
      colors: Vec::new(),
      depth: Some(Self::create(timer, "timed depth", size, Self::DEPTH)),
    }
  }

  fn create(
    timer: &GpuPassTimer,
    label: &'static str,
    [width, height]: [u32; 2],
    format: wgpu::TextureFormat,
  ) -> wgpu::Texture {
    timer.device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_SRC,
      texture_binding_view_dimension: None,
      view_formats: &[],
    })
  }

  /// Its depth, for a pass after it to read or copy.
  ///
  /// # Panics
  ///
  /// Panics where it has none.
  pub(crate) fn get_depth(&self) -> &wgpu::Texture {
    self.depth.as_ref().expect("the target has a depth")
  }

  /// Draws into it once by `record`, for a pass after it to read.
  pub(crate) fn draw(&self, timer: &GpuPassTimer, record: &dyn Fn(&mut wgpu::RenderPass<'_>)) {
    let mut encoder: wgpu::CommandEncoder = timer.device.create_command_encoder(&Default::default());

    record(&mut self.begin(&mut encoder, None));
    timer.queue.submit([encoder.finish()]);
  }

  /// Begins a pass drawing into it, stamped as `stamps` says.
  pub(crate) fn begin<'e>(
    &self,
    encoder: &'e mut wgpu::CommandEncoder,
    stamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
  ) -> wgpu::RenderPass<'e> {
    let view = |texture: &wgpu::Texture| texture.create_view(&wgpu::TextureViewDescriptor::default());
    let colors: Vec<wgpu::TextureView> = self.colors.iter().map(view).collect();
    let depth: Option<wgpu::TextureView> = self.depth.as_ref().map(view);
    let colors: Vec<Option<wgpu::RenderPassColorAttachment<'_>>> = colors
      .iter()
      .map(|view| {
        Some(wgpu::RenderPassColorAttachment {
          view,
          depth_slice: None,
          resolve_target: None,
          ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
            store: wgpu::StoreOp::Store,
          },
        })
      })
      .collect();

    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("timed pass"),
      color_attachments: &colors,
      depth_stencil_attachment: depth.as_ref().map(|view| wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(0.0),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      timestamp_writes: stamps,
      occlusion_query_set: None,
      multiview_mask: None,
    })
  }

  /// The share of its texels a pass recorded by `record` draws over: in its first colour where it has one, else in its
  /// depth.
  pub(crate) fn measure_cover(&self, timer: &GpuPassTimer, record: &dyn Fn(&mut wgpu::RenderPass<'_>)) -> f32 {
    self.measure_cover_of(timer, self.colors.first().unwrap_or_else(|| self.get_depth()), record)
  }

  /// The share of its texels a pass recorded by `record` draws over in its colour `index`.
  pub(crate) fn measure_color_cover(
    &self,
    timer: &GpuPassTimer,
    index: usize,
    record: &dyn Fn(&mut wgpu::RenderPass<'_>),
  ) -> f32 {
    self.measure_cover_of(timer, &self.colors[index], record)
  }

  fn measure_cover_of(
    &self,
    timer: &GpuPassTimer,
    texture: &wgpu::Texture,
    record: &dyn Fn(&mut wgpu::RenderPass<'_>),
  ) -> f32 {
    let (width, height): (u32, u32) = (texture.width(), texture.height());
    let texel: u32 = texture
      .format()
      .block_copy_size(None)
      .expect("the target's format is copied by the texel");
    let row: u32 = (width * texel).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let drawn: wgpu::Buffer = timer.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("drawn texels"),
      size: u64::from(row * height),
      usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });

    self.draw(timer, record);

    let mut encoder: wgpu::CommandEncoder = timer.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
      texture.as_image_copy(),
      wgpu::TexelCopyBufferInfo {
        buffer: &drawn,
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(row),
          rows_per_image: None,
        },
      },
      texture.size(),
    );
    timer.queue.submit([encoder.finish()]);

    let words: Vec<u32> = timer.read_words(&drawn);
    let covered: usize = words
      .chunks_exact(row as usize / 4)
      .flat_map(|row| row[..(width * texel) as usize / 4].chunks_exact(texel as usize / 4))
      .filter(|texel| texel.iter().any(|word| *word != 0))
      .count();

    covered as f32 / (width * height) as f32
  }
}
