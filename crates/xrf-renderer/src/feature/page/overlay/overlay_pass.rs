use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineMap, RasterContext, RenderPipelineDescription, VertexLayout};

use crate::feature::page::overlay::overlay_draw::OverlayDraw;
use crate::feature::page::overlay::overlay_parameters::OverlayParameters;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::scene::level::page::helpers::gpu::helper_icon_atlas::HelperIconAtlas;
use crate::scene::level::page::helpers::gpu::helper_icon_instance::HelperIconInstance;
use crate::scene::level::page::helpers::gpu::helper_vertex::HelperVertex;
use crate::scene::level::page::level_overlays::LevelOverlays;

/// Draws a viewport's overlays into the window's pass after its frame: triangles, lines as quads, points as discs, the
/// sun's disc, and the helpers' wires and icons.
///
/// Sizes follow the viewport's layout scale. The window's pass has no depth, so the shader tests against the scene's.
pub(crate) struct OverlayPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  /// Layout of the helper icon atlas and its sampler, the icons' third group.
  atlas_layout: wgpu::BindGroupLayout,
  /// Icon atlas, or `None` when it does not decode, in which case no icon is drawn.
  atlas: Option<wgpu::BindGroup>,
  /// Pipelines per target format (a window's, a capture's or a recording's), built when a window is prepared.
  pipelines: PipelineMap<wgpu::TextureFormat, OverlayPipelines>,
}

impl OverlayPass {
  /// Alpha blend of the triangles and the helpers, with alpha composited "over", so an opaque frame stays opaque under
  /// them.
  const BLEND: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::SrcAlpha,
      dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
      operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent::OVER,
  };

  pub(crate) fn new(queue: &wgpu::Queue, source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> Self {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = OverlayParameters::create_layout(device);
    let atlas_layout: wgpu::BindGroupLayout = Self::create_atlas_layout(device);
    let atlas: Option<wgpu::BindGroup> = HelperIconAtlas::new(device, queue)
      .inspect_err(|error| log::error!("Helper icons not drawn: {error}"))
      .ok()
      .map(|atlas| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
          label: Some("helper icon atlas"),
          layout: &atlas_layout,
          entries: &[
            wgpu::BindGroupEntry {
              binding: 0,
              resource: wgpu::BindingResource::TextureView(&atlas.view),
            },
            wgpu::BindGroupEntry {
              binding: 1,
              resource: wgpu::BindingResource::Sampler(&atlas.sampler),
            },
          ],
        })
      });

    Self {
      layout,
      view_layout: view_layout.clone(),
      atlas_layout,
      atlas,
      pipelines: PipelineMap::new(source.cache),
    }
  }

  /// Creates the layout of the icon atlas, whose size gives an icon's cell, and its filtering sampler.
  fn create_atlas_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("helper icon atlas"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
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
    })
  }

  /// Rebuilds the pipelines from a reloaded library; a broken edit keeps the last good ones.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    let layouts: [&wgpu::BindGroupLayout; 3] = [&self.view_layout, &self.layout, &self.atlas_layout];

    if let Err(error) = self
      .pipelines
      .refresh(source.cache, |format| Self::create_pipeline(source, layouts, format))
    {
      log::error!("Overlay shader rejected, drawing with the last one: {error}");
    }
  }

  /// Builds the pipelines for a window format unless they are built.
  ///
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn prepare(&mut self, source: PipelineSource<'_>, format: wgpu::TextureFormat) -> XrfResult {
    let layouts: [&wgpu::BindGroupLayout; 3] = [&self.view_layout, &self.layout, &self.atlas_layout];

    self
      .pipelines
      .prepare(format, |format| Self::create_pipeline(source, layouts, format))
  }

  /// Creates every overlay pipeline for a window format, with the `layouts` of the view, the overlays and the atlas.
  fn create_pipeline(
    source: PipelineSource<'_>,
    [view_layout, layout, atlas_layout]: [&wgpu::BindGroupLayout; 3],
    format: wgpu::TextureFormat,
  ) -> XrfResult<OverlayPipelines> {
    // Every pipeline binds the camera and the overlays' parameters; only the icons bind the atlas, as a third group.
    let groups: [Option<&wgpu::BindGroupLayout>; 2] = [Some(view_layout), Some(layout)];
    let iconed: [Option<&wgpu::BindGroupLayout>; 3] = [groups[0], groups[1], Some(atlas_layout)];
    let create = |kind: OverlayPipelineKind| -> XrfResult<wgpu::RenderPipeline> {
      source.get_render_pipeline(
        &RenderPipelineDescription::new(kind.vertex, "frame/overlay", kind.vertex)
          .with_fragment(kind.fragment)
          .with_bind_group_layouts(if kind.is_iconed { &iconed } else { &groups })
          .with_vertex_layout(kind.layout)
          .with_primitive(wgpu::PrimitiveState {
            topology: kind.topology,
            ..Default::default()
          })
          .with_target(wgpu::ColorTargetState {
            format,
            blend: kind.blend,
            write_mask: wgpu::ColorWrites::ALL,
          }),
      )
    };

    Ok(OverlayPipelines {
      triangles: create(OverlayPipelineKind {
        vertex: "vs_triangle",
        fragment: "fs_triangle",
        topology: wgpu::PrimitiveTopology::TriangleList,
        layout: VertexLayout::new(
          (LevelOverlays::TRIANGLE_VERTEX_FLOATS * size_of::<f32>()) as u64,
          wgpu::VertexStepMode::Vertex,
          &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
        ),
        blend: Some(Self::BLEND),
        is_iconed: false,
      })?,
      // A segment is an instance of a six-vertex quad as wide as it asks, since a line list draws one pixel wide.
      lines: create(OverlayPipelineKind {
        vertex: "vs_line",
        fragment: "fs_line",
        topology: wgpu::PrimitiveTopology::TriangleList,
        layout: VertexLayout::new(
          (LevelOverlays::LINE_FLOATS * size_of::<f32>()) as u64,
          wgpu::VertexStepMode::Instance,
          &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32, 3 => Float32x3, 4 => Float32x4],
        ),
        blend: None,
        is_iconed: false,
      })?,
      sun: create(OverlayPipelineKind {
        vertex: "vs_sun",
        fragment: "fs_sun",
        topology: wgpu::PrimitiveTopology::TriangleList,
        layout: VertexLayout::new(
          (LevelOverlays::SUN_FLOATS * size_of::<f32>()) as u64,
          wgpu::VertexStepMode::Instance,
          &wgpu::vertex_attr_array![0 => Float32x4],
        ),
        blend: None,
        is_iconed: false,
      })?,
      points: create(OverlayPipelineKind {
        vertex: "vs_point",
        fragment: "fs_point",
        topology: wgpu::PrimitiveTopology::TriangleList,
        layout: VertexLayout::new(
          (LevelOverlays::POINT_FLOATS * size_of::<f32>()) as u64,
          wgpu::VertexStepMode::Instance,
          &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
        ),
        blend: None,
        is_iconed: false,
      })?,
      wires: create(OverlayPipelineKind {
        vertex: "vs_helper",
        fragment: "fs_helper",
        topology: wgpu::PrimitiveTopology::LineList,
        layout: VertexLayout::new(
          HelperVertex::SIZE,
          wgpu::VertexStepMode::Vertex,
          &HelperVertex::ATTRIBUTES,
        ),
        blend: Some(Self::BLEND),
        is_iconed: false,
      })?,
      icons: create(OverlayPipelineKind {
        vertex: "vs_helper_icon",
        fragment: "fs_helper_icon",
        topology: wgpu::PrimitiveTopology::TriangleList,
        layout: VertexLayout::new(
          HelperIconInstance::SIZE,
          wgpu::VertexStepMode::Instance,
          &HelperIconInstance::ATTRIBUTES,
        ),
        blend: Some(Self::BLEND),
        is_iconed: true,
      })?,
    })
  }

  /// Draws the page's overlays, where given, then the helpers of every kept object and over them those of the singled
  /// out ones. The pass must already have the view's viewport and scissor.
  pub(crate) fn draw(&self, context: &mut RasterContext<'_>, format: wgpu::TextureFormat, draw: OverlayDraw<'_>) {
    let Some(pipelines) = self.pipelines.get(&format) else {
      return;
    };

    context.bind(draw.parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_bind_group(0, &draw.view.bind_group, &[]);

    if let Some(overlays) = draw.overlays {
      if let Some((buffer, count)) = &overlays.triangles {
        pass.set_pipeline(&pipelines.triangles);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..*count, 0..1);
      }

      for (buffer, count) in [&overlays.lines, &overlays.skeleton_lines].into_iter().flatten() {
        pass.set_pipeline(&pipelines.lines);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..6, 0..*count);
      }

      if let Some((buffer, count)) = &overlays.points {
        pass.set_pipeline(&pipelines.points);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..6, 0..*count);
      }

      if let Some(buffer) = &overlays.sun {
        pass.set_pipeline(&pipelines.sun);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..6, 0..1);
      }
    }

    for part in draw.helpers.in_order() {
      if let Some(wires) = part.wires {
        pass.set_pipeline(&pipelines.wires);
        pass.set_vertex_buffer(0, wires.buffer.slice(..));
        pass.draw(0..wires.count, 0..1);
      }

      if let (Some(icons), Some(atlas)) = (part.icons, &self.atlas) {
        pass.set_pipeline(&pipelines.icons);
        pass.set_bind_group(2, atlas, &[]);
        pass.set_vertex_buffer(0, icons.buffer.slice(..));
        pass.draw(0..6, 0..icons.count);
      }
    }
  }
}

/// Overlay pipelines for one target format.
struct OverlayPipelines {
  triangles: wgpu::RenderPipeline,
  lines: wgpu::RenderPipeline,
  sun: wgpu::RenderPipeline,
  points: wgpu::RenderPipeline,
  wires: wgpu::RenderPipeline,
  icons: wgpu::RenderPipeline,
}

/// Settings that differ between the overlay pipelines.
struct OverlayPipelineKind {
  vertex: &'static str,
  fragment: &'static str,
  topology: wgpu::PrimitiveTopology,
  layout: VertexLayout,
  blend: Option<wgpu::BlendState>,
  is_iconed: bool,
}
