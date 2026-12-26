use xrf_error::XrfResult;
use xrf_renderer_core::{
  BufferInit, ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet, RasterContext,
  RenderPipelineDescription,
};

use crate::context::gpu_requirements::can_trace;
use crate::feature::lighting::lights::contact::contact_march_permutation::ContactMarchPermutation;
use crate::feature::lighting::lights::contact::light_contact::LightContact;
use crate::feature::lighting::lights::contact::light_contact_parameters::LightContactParameters;
use crate::feature::lighting::lights::draw::lights_draw::LightsDraw;
use crate::feature::lighting::lights::lights_parameters::LightsParameters;
use crate::feature::lighting::lights::tiles::light_tile_list::LightTileList;
use crate::feature::lighting::lights::tiles::light_tile_list_parameters::LightTileListParameters;
use crate::feature::lighting::lights::tiles::light_tile_parameters::LightTileParameters;
use crate::feature::lighting::lights::tracing::light_trace_bindings::LightTraceBindings;
use crate::feature::lighting::lights::tracing::light_tracing_parameters::LightTracingParameters;
use crate::feature::lighting::lights::visibility::light_binning_parameters::LightBinningParameters;
use crate::feature::lighting::lights::visibility::light_shadowing_parameters::LightShadowingParameters;
use crate::feature::lighting::lights::visibility::light_visibility_parameters::LightVisibilityParameters;
use crate::feature::tracing::view_tlas::trace_parameters::TraceParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Lights the frame with the local lights in view.
///
/// It bins them into clusters of the view and lists the tiles of the frame they may reach. Over those tiles it marches
/// contact shadows towards the strongest at half the frame's size, finds how much of each shadowed light every pixel
/// sees, from the shadow atlas or traced, then adds every light to the frame's light after the sun.
pub(crate) struct LightsPass {
  layouts: LightsLayouts,
  pipelines: PipelineSet<LightsPipelines>,
  tile_reset: wgpu::Buffer,
}

/// Bind group layouts of the lights' passes: the view, the shared lights, the projectors' textures, and each pass's
/// own.
struct LightsLayouts {
  view: wgpu::BindGroupLayout,
  texture: wgpu::BindGroupLayout,
  lights: wgpu::BindGroupLayout,
  binning: wgpu::BindGroupLayout,
  tile_list: wgpu::BindGroupLayout,
  tiles: wgpu::BindGroupLayout,
  contact: wgpu::BindGroupLayout,
  shadowing: wgpu::BindGroupLayout,
  visibility: wgpu::BindGroupLayout,
  tracing: wgpu::BindGroupLayout,
  /// Layout of the scene's trace, on a device with ray queries.
  trace: Option<wgpu::BindGroupLayout>,
}

impl LightsLayouts {
  fn new(device: &wgpu::Device, view: &wgpu::BindGroupLayout, texture: &wgpu::BindGroupLayout) -> Self {
    Self {
      view: view.clone(),
      texture: texture.clone(),
      lights: LightsParameters::create_layout(device),
      binning: LightBinningParameters::create_layout(device),
      tile_list: LightTileListParameters::create_layout(device),
      tiles: LightTileParameters::create_layout(device),
      contact: LightContactParameters::create_layout(device),
      shadowing: LightShadowingParameters::create_layout(device),
      visibility: LightVisibilityParameters::create_layout(device),
      tracing: LightTracingParameters::create_layout(device),
      trace: can_trace(device).then(|| TraceParameters::create_layout(device)),
    }
  }
}

/// Pipelines of the lights; those that read the contact shadows are made both without and with them.
struct LightsPipelines {
  binning: wgpu::ComputePipeline,
  tile_list: wgpu::ComputePipeline,
  contact: wgpu::ComputePipeline,
  visibility: ContactPipelines<wgpu::ComputePipeline>,
  /// Traced visibility, on a device with ray queries.
  traced: Option<wgpu::ComputePipeline>,
  /// Draws by the engine's light, and split into the anchored levels' diffuse and coloured specular.
  draw: ContactPipelines<wgpu::RenderPipeline>,
  split_draw: ContactPipelines<wgpu::RenderPipeline>,
}

/// Pipelines made without the contact shadows and with them.
struct ContactPipelines<P> {
  unmarched: P,
  marched: P,
}

impl<P> ContactPipelines<P> {
  /// Creates both pipelines by `create`, each from its permutation.
  fn new(create: impl Fn(&ContactMarchPermutation) -> XrfResult<P>) -> XrfResult<Self> {
    Ok(Self {
      unmarched: create(&ContactMarchPermutation { contact_marched: false })?,
      marched: create(&ContactMarchPermutation { contact_marched: true })?,
    })
  }

  fn get(&self, contact: LightContact) -> &P {
    match contact {
      LightContact::Unmarched => &self.unmarched,
      LightContact::Marched => &self.marched,
    }
  }
}

impl LightsPass {
  /// Invocations of a binning workgroup, as the shader declares it.
  pub(crate) const BINNING_WORKGROUP: u32 = 64;

  /// Clusters of the view, 16 across, 9 down and 24 along it, as `common/light_clusters` declares them.
  pub(crate) const LIGHT_CLUSTERS: u32 = 16 * 9 * 24;

  /// Most lights in one cluster; any more reaching it go unlit there.
  pub(crate) const LIGHT_CLUSTER_CAPACITY: u32 = 64;

  /// Bind group of the texture cache in the traced visibility, after the scene's trace.
  const TEXTURE_GROUP: u32 = 4;

  /// Format of the visibility: one light's share per channel, four lights a layer.
  pub(crate) const VISIBILITY_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

  /// Layers of the visibility.
  pub(crate) const VISIBILITY_LAYERS: u32 = 2;

  /// Format of the lights' contact shadows: each channel holds a light's record and the share of it kept, four a layer.
  pub(crate) const CONTACT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Uint;

  /// Contact shadow slots in one layer.
  pub(crate) const CONTACT_LAYER_SLOTS: u32 = 4;

  /// Format of the weight a light must reach to be among those marched towards.
  pub(crate) const THRESHOLD_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

  /// # Errors
  ///
  /// Returns an error when a shader does not compose or compile.
  pub(crate) fn new(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layouts: LightsLayouts = LightsLayouts::new(device, view_layout, texture_layout);
    let pipelines: LightsPipelines = Self::create_pipelines(source, &layouts)?;

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, pipelines),
      layouts,
      tile_reset: BufferInit::create(
        device,
        &wgpu::util::BufferInitDescriptor {
          label: Some("light tile reset"),
          contents: bytemuck::cast_slice(&LightTileList::RESET),
          usage: wgpu::BufferUsages::COPY_SRC,
        },
      ),
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipelines
      .refresh(source.cache, || Self::create_pipelines(source, &self.layouts))
    {
      log::error!("Lights rejected, lighting with the last one: {error}");
    }
  }

  /// Bins the view's light records into the 16x9x24 clusters the lights pass reads.
  pub(crate) fn record_binning(&self, context: &mut ComputeContext<'_>, parameters: &LightBinningParameters) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.binning);
    pass.dispatch_workgroups(Self::LIGHT_CLUSTERS.div_ceil(Self::BINNING_WORKGROUP), 1, 1);
  }

  /// Lists the tiles of a frame of `size` pixels its lights may reach.
  pub(crate) fn record_tile_list(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &LightTileListParameters,
    (width, height): (u32, u32),
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.tile_list);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.dispatch_workgroups(
      width.div_ceil(LightTileList::TILE),
      height.div_ceil(LightTileList::TILE),
      1,
    );
  }

  /// Returns what the tile list is reset from each frame (`LightTileList::RESET`).
  pub(crate) fn get_tile_reset(&self) -> &wgpu::Buffer {
    &self.tile_reset
  }

  /// Marches contact shadows towards each texel's strongest lights over the frame's `tiles`, at half its size.
  pub(crate) fn record_contact(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &LightsParameters<'_>,
    contact: &LightContactParameters,
    tiles: LightTileList,
  ) {
    context.bind(parameters);
    context.bind(contact);
    context.bind(&tiles.to_read());

    let args: &wgpu::Buffer = context.get_buffer(tiles.args);
    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.contact);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.dispatch_workgroups_indirect(args, LightTileList::DISPATCH_OFFSET);
  }

  /// Finds how much of each shadowed light every pixel of the frame's `tiles` sees, reading the contact shadows when
  /// marched.
  pub(crate) fn record_visibility(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &LightsParameters<'_>,
    shadowing: &LightShadowingParameters<'_>,
    tiles: LightTileList,
    contact: LightContact,
  ) {
    context.bind(parameters);
    context.bind(shadowing);
    context.bind(&tiles.to_read());

    let args: &wgpu::Buffer = context.get_buffer(tiles.args);
    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(self.pipelines.visibility.get(contact));
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.dispatch_workgroups_indirect(args, LightTileList::QUARTER_DISPATCH_OFFSET);
  }

  /// Traces how much of each shadowed light every pixel of the frame's `tiles` sees; does nothing without ray queries.
  pub(crate) fn record_tracing(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &LightsParameters<'_>,
    bindings: LightTraceBindings<'_>,
    tiles: LightTileList,
  ) {
    let Some(pipeline) = &self.pipelines.traced else {
      return;
    };

    context.bind(parameters);
    context.bind(bindings.tracing);
    context.bind(bindings.trace);
    context.bind(&tiles.to_read());

    let args: &wgpu::Buffer = context.get_buffer(tiles.args);
    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_bind_group(Self::TEXTURE_GROUP, bindings.textures, &[]);
    pass.dispatch_workgroups_indirect(args, LightTileList::QUARTER_DISPATCH_OFFSET);
  }

  /// Adds every light to the light target as `draw` says; a split draw writes the specular into the pass's second
  /// target.
  pub(crate) fn record_draw(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &LightsParameters<'_>,
    visibility: &LightVisibilityParameters,
    textures: &wgpu::BindGroup,
    draw: LightsDraw,
  ) {
    context.bind(parameters);
    context.bind(visibility);
    context.bind(&draw.tiles.to_read());

    let args: &wgpu::Buffer = context.get_buffer(draw.tiles.args);
    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    let pipelines: &ContactPipelines<wgpu::RenderPipeline> = if draw.is_split {
      &self.pipelines.split_draw
    } else {
      &self.pipelines.draw
    };

    pass.set_pipeline(pipelines.get(draw.contact));
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_bind_group(2, textures, &[]);
    pass.draw_indirect(args, LightTileList::DRAW_OFFSET);
  }

  fn create_pipelines(source: PipelineSource<'_>, layouts: &LightsLayouts) -> XrfResult<LightsPipelines> {
    let additive: wgpu::BlendComponent = wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::One,
      dst_factor: wgpu::BlendFactor::One,
      operation: wgpu::BlendOperation::Add,
    };
    let added: wgpu::ColorTargetState = wgpu::ColorTargetState {
      format: ViewTargets::LIGHT,
      blend: Some(wgpu::BlendState {
        color: additive,
        alpha: additive,
      }),
      write_mask: wgpu::ColorWrites::ALL,
    };
    // Draws `fragment` into `targets` targets, adding to each.
    let create_draws = |fragment: &'static str, targets: usize| {
      ContactPipelines::new(|permutation| {
        source.get_render_pipeline(
          &RenderPipelineDescription::new("lights", ContactMarchPermutation::LIGHTS_MODULE, "vs_light_tiles")
            .with_fragment(fragment)
            .with_permutation(permutation)
            .with_bind_group_layouts(&[
              Some(&layouts.view),
              Some(&layouts.lights),
              Some(&layouts.texture),
              Some(&layouts.visibility),
              None,
              Some(&layouts.tiles),
            ])
            .with_targets(vec![Some(added.clone()); targets]),
        )
      })
    };

    Ok(LightsPipelines {
      binning: source.get_compute_pipeline(
        &ComputePipelineDescription::new("light binning", "frame/light_binning", "cs_bin")
          .with_bind_group_layouts(&[Some(&layouts.binning)]),
      )?,
      tile_list: source.get_compute_pipeline(
        &ComputePipelineDescription::new("light tile list", "frame/light_tile_list", "cs_list_light_tiles")
          .with_bind_group_layouts(&[Some(&layouts.view), Some(&layouts.tile_list)]),
      )?,
      contact: source.get_compute_pipeline(
        &ComputePipelineDescription::new("light contact", "frame/light_contact", "cs_light_contact")
          .with_bind_group_layouts(&[
            Some(&layouts.view),
            Some(&layouts.lights),
            None,
            Some(&layouts.contact),
            None,
            Some(&layouts.tiles),
          ]),
      )?,
      visibility: ContactPipelines::new(|permutation| {
        source.get_compute_pipeline(
          &ComputePipelineDescription::new(
            "light visibility",
            ContactMarchPermutation::VISIBILITY_MODULE,
            "cs_visibility",
          )
          .with_permutation(permutation)
          .with_bind_group_layouts(&[
            Some(&layouts.view),
            Some(&layouts.lights),
            None,
            Some(&layouts.shadowing),
            None,
            Some(&layouts.tiles),
          ]),
        )
      })?,
      traced: layouts
        .trace
        .as_ref()
        .map(|trace| {
          source.get_compute_pipeline(
            &ComputePipelineDescription::new("light tracing", "frame/light_tracing", "cs_visibility_traced")
              .with_bind_group_layouts(&[
                Some(&layouts.view),
                Some(&layouts.lights),
                Some(&layouts.tracing),
                Some(trace),
                Some(&layouts.texture),
                Some(&layouts.tiles),
              ]),
          )
        })
        .transpose()?,
      draw: create_draws("fs_lights", 1)?,
      // The light, then the specular split from it, both added.
      split_draw: create_draws("fs_lights_split", 2)?,
    })
  }
}
