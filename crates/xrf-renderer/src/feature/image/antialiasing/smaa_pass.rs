use xrf_error::{XrfError, XrfResult};
use xrf_image::{PngFile, RgbaImage};
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::asset::render_assets::RenderAssets;
use crate::feature::image::antialiasing::smaa_parameters::SmaaParameters;
use crate::feature::image::antialiasing::smaa_stage::SmaaStage;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;

/// Asset paths of `AreaTex` and `SearchTex` from SMAA v2.8 (MIT, Jorge Jimenez et al.), as shipped in three.js's
/// `SMAANode`.
const AREA_TEXTURE: &str = "smaa/area.png";
const SEARCH_TEXTURE: &str = "smaa/search.png";

/// SMAA 1x over a viewport's drawn scene, into its own target: edges, blend weights, then the blend.
pub(crate) struct SmaaPass {
  layout: wgpu::BindGroupLayout,
  /// Pipelines of the edges, the weights and the blend.
  pipelines: PipelineSet<[wgpu::RenderPipeline; SmaaStage::COUNT]>,
  area: wgpu::TextureView,
  search: wgpu::TextureView,
  linear: wgpu::Sampler,
  point: wgpu::Sampler,
}

impl SmaaPass {
  /// Format of the edges and the blend weights.
  pub(crate) const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile, or a lookup texture does not decode.
  pub(crate) fn new(queue: &wgpu::Queue, source: PipelineSource<'_>) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = SmaaParameters::create_layout(device);
    let area: RgbaImage = PngFile::decode(RenderAssets::read(AREA_TEXTURE)?)
      .map_err(|error| XrfError::internal(format!("SMAA's area texture does not decode: {error}")))?;
    let search: RgbaImage = PngFile::decode(RenderAssets::read(SEARCH_TEXTURE)?)
      .map_err(|error| XrfError::internal(format!("SMAA's search texture does not decode: {error}")))?;
    let area_texels: Vec<u8> = area.pixels().flat_map(|it| [it.0[0], it.0[1]]).collect();
    // The search texture is grey, so any colour channel holds its value.
    let search_texels: Vec<u8> = search.pixels().map(|it| it.0[0]).collect();

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, &layout)?),
      area: Self::create_lookup(
        device,
        queue,
        (area.width(), area.height()),
        wgpu::TextureFormat::Rg8Unorm,
        &area_texels,
      ),
      search: Self::create_lookup(
        device,
        queue,
        (search.width(), search.height()),
        wgpu::TextureFormat::R8Unorm,
        &search_texels,
      ),
      linear: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("smaa linear"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
      point: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("smaa point"),
        ..Default::default()
      }),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones if it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipelines
      .refresh(source.cache, || Self::create_pipelines(source, &self.layout))
    {
      log::error!("SMAA rejected, antialiasing with the last one: {error}");
    }
  }

  /// Returns the area and search lookups.
  pub(crate) fn get_lookups(&self) -> [&wgpu::TextureView; 2] {
    [&self.area, &self.search]
  }

  /// Returns the linear and point samplers of the stages.
  pub(crate) fn get_samplers(&self) -> [&wgpu::Sampler; 2] {
    [&self.linear, &self.point]
  }

  /// Draws one of the three stages into the pass's target.
  pub(crate) fn record(&self, context: &mut RasterContext<'_>, stage: SmaaStage, parameters: &SmaaParameters<'_>) {
    context.get_pass().set_pipeline(&self.pipelines[stage.get_index()]);
    context.bind(parameters);
    context.get_pass().draw(0..3, 0..1);
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<[wgpu::RenderPipeline; 3]> {
    let create = |fragment: &'static str, format: wgpu::TextureFormat| {
      create_fullscreen_pipeline(source, "frame/smaa", fragment, &[Some(layout)], format)
    };

    Ok([
      create("fs_smaa_edges", Self::TARGET_FORMAT)?,
      create("fs_smaa_weights", Self::TARGET_FORMAT)?,
      create("fs_smaa_blend", ViewTargets::SCENE)?,
    ])
  }

  fn create_lookup(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    texels: &[u8],
  ) -> wgpu::TextureView {
    use wgpu::util::DeviceExt;

    device
      .create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
          label: Some("smaa lookup"),
          size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        },
        Default::default(),
        texels,
      )
      .create_view(&Default::default())
  }
}
