use xrf_error::XrfResult;
use xrf_renderer_core::{
  ComputeContext, ComputePipelineDescription, FrameGraph, GraphBindings, GraphTexture, PassParameters, PipelineSet,
};

use crate::context::gpu_requirements::REQUIRED_STORAGE_TEXTURES_PER_STAGE;
use crate::feature::scene::pyramid::cover_pyramid::CoverPyramid;
use crate::feature::scene::pyramid::cover_pyramid_depth_parameters::CoverPyramidDepthParameters;
use crate::feature::scene::pyramid::cover_pyramid_level_parameters::CoverPyramidLevelParameters;
use crate::feature::scene::pyramid::depth_pyramid_pipelines::DepthPyramidPipelines;
use crate::feature::scene::pyramid::pyramid_depth_parameters::PyramidDepthParameters;
use crate::feature::scene::pyramid::pyramid_level_parameters::PyramidLevelParameters;
use crate::feature::scene::pyramid::pyramid_reduction::PyramidReduction;
use crate::feature::scene::pyramid::pyramid_reduction_permutation::PyramidReductionPermutation;
use crate::feature::scene::pyramid::pyramid_reduction_pipelines::PyramidReductionPipelines;
use crate::frame::targets::depth_pyramid::DepthPyramid;
use crate::pass::build::pipeline_source::PipelineSource;

/// Reduces a viewport's depth into a pyramid, to the farthest under each texel or the nearest, a tile at a time as AMD's
/// single-pass downsampler: the depth into the first `TILE_LEVELS` levels, then each sixth level into up to six above
/// it, a dispatch each. And a rain shadow map into a pyramid of both, a dispatch a level.
pub(crate) struct DepthPyramidPass {
  /// Reading the depth, then a level, into tile levels; then the cover's depth, then a level of it.
  layouts: [wgpu::BindGroupLayout; 4],
  /// The texel a tile level past a pyramid's top is bound to, which nothing reads.
  unused_level: wgpu::TextureView,
  pipelines: PipelineSet<DepthPyramidPipelines>,
}

const _: () = assert!(DepthPyramidPass::TILE_LEVELS <= REQUIRED_STORAGE_TEXTURES_PER_STAGE);

impl DepthPyramidPass {
  /// Invocations a cover reduction's workgroup runs a side, as `shaders/frame/pyramid.wgsl` declares them.
  pub(crate) const WORKGROUP: u32 = 8;
  /// Levels a tile spans, `TILE_LEVELS` in `shaders/frame/pyramid.wgsl`: 64 by 64 texels of its first down to one of its
  /// last, each written from one shader.
  pub(crate) const TILE_LEVELS: u32 = 7;

  pub(crate) fn new(source: PipelineSource<'_>) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layouts: [wgpu::BindGroupLayout; 4] = [
      PyramidDepthParameters::create_layout(device),
      PyramidLevelParameters::create_layout(device),
      CoverPyramidDepthParameters::create_layout(device),
      CoverPyramidLevelParameters::create_layout(device),
    ];
    let unused_level: wgpu::TextureView = device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some("unused pyramid level"),
        size: wgpu::Extent3d::default(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DepthPyramid::FORMAT,
        usage: wgpu::TextureUsages::STORAGE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
      })
      .create_view(&Default::default());

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, &layouts)?),
      layouts,
      unused_level,
    })
  }

  /// The levels a pyramid of `levels` levels is reduced from after the depth, a dispatch each: every sixth from the
  /// tiles' last, while a level stands above it.
  pub(crate) fn get_level_dispatches(levels: u32) -> impl Iterator<Item = u32> {
    (Self::TILE_LEVELS - 1..levels.saturating_sub(1)).step_by(Self::TILE_LEVELS as usize - 1)
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipelines
      .refresh(source.cache, || Self::create_pipelines(source, &self.layouts))
    {
      log::error!("Depth pyramid rejected, reducing with the last one: {error}");
    }
  }

  /// Declares the compute pass `name` reducing the frame's `depth`, as it stands then, into `pyramid`, keeping the depth
  /// `reduction` names; each level is its own graph resource.
  pub(crate) fn add_passes<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
    name: &'static str,
    (pyramid, depth): (&'a DepthPyramid, GraphTexture),
    reduction: PyramidReduction,
  ) {
    let label: &'static str = match reduction {
      PyramidReduction::Farthest => "depth pyramid level",
      PyramidReduction::Nearest => "nearest depth level",
    };
    let mut levels: Vec<GraphTexture> = pyramid
      .level_views
      .iter()
      .map(|view| bindings.import_view(&mut *graph, label, view))
      .collect();
    let tile_last: u32 = Self::TILE_LEVELS - 1;
    let tops: Vec<u32> = Self::get_level_dispatches(pyramid.levels).collect();
    // Past the top, the unused texel: bound only where the last dispatch's tile reaches past it, so a pyramid its tiles
    // fill shares nothing with another pass.
    if tops.last().map_or(tile_last, |base| base + tile_last) >= pyramid.levels {
      levels.push(bindings.import_view(&mut *graph, "unused pyramid level", &self.unused_level));
    }

    let level = |index: u32| levels[(index as usize).min(levels.len() - 1)];
    let from_depth: PyramidDepthParameters = PyramidDepthParameters {
      source_depth: depth,
      tile_level_0: level(0),
      tile_level_1: level(1),
      tile_level_2: level(2),
      tile_level_3: level(3),
      tile_level_4: level(4),
      tile_level_5: level(5),
      tile_level_6: level(6),
    };
    let from_levels: Vec<(PyramidLevelParameters, (u32, u32))> = tops
      .iter()
      .map(|&base| {
        let parameters: PyramidLevelParameters = PyramidLevelParameters {
          source_level: level(base),
          tile_level_1: level(base + 1),
          tile_level_2: level(base + 2),
          tile_level_3: level(base + 3),
          tile_level_4: level(base + 4),
          tile_level_5: level(base + 5),
          tile_level_6: level(base + 6),
        };

        (parameters, pyramid.get_level_size(base + tile_last))
      })
      .collect();
    let pipelines: &'a PyramidReductionPipelines = &self.pipelines.reductions[reduction.get_index()];
    let groups: (u32, u32) = pyramid.get_level_size(tile_last);

    from_levels
      .iter()
      .fold(
        graph.add_compute_pass(name).parameters(&from_depth),
        |builder, (parameters, _)| builder.parameters(parameters),
      )
      .record(move |context| {
        context.bind(&from_depth);
        context.get_pass().set_pipeline(&pipelines.from_depth);
        context.get_pass().dispatch_workgroups(groups.0, groups.1, 1);

        for (parameters, (columns, rows)) in &from_levels {
          context.bind(parameters);
          context.get_pass().set_pipeline(&pipelines.from_level);
          context.get_pass().dispatch_workgroups(*columns, *rows, 1);
        }
      });
  }

  /// Reduces a rain shadow map into its pyramid's first level, then each level into the next, a dispatch each.
  pub(crate) fn record_cover(
    &self,
    context: &mut ComputeContext<'_>,
    pyramid: &CoverPyramid,
    first: &CoverPyramidDepthParameters,
    levels: &[CoverPyramidLevelParameters],
  ) {
    for level in 0..pyramid.levels as usize {
      let size: u32 = pyramid.get_level_size(level as u32);

      match level {
        0 => context.bind(first),
        _ => context.bind(&levels[level - 1]),
      }

      let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

      pass.set_pipeline(&self.pipelines.cover[usize::from(level > 0)]);
      pass.dispatch_workgroups(size.div_ceil(Self::WORKGROUP), size.div_ceil(Self::WORKGROUP), 1);
    }
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    [depth_layout, level_layout, cover_layout, cover_level_layout]: &[wgpu::BindGroupLayout; 4],
  ) -> XrfResult<DepthPyramidPipelines> {
    let cover = |entry: &'static str, layout: &wgpu::BindGroupLayout| -> XrfResult<wgpu::ComputePipeline> {
      source.get_compute_pipeline(
        &ComputePipelineDescription::new(entry, "frame/pyramid", entry).with_bind_group_layouts(&[Some(layout)]),
      )
    };
    let reduction = |reduction: PyramidReduction| -> XrfResult<PyramidReductionPipelines> {
      let permutation: PyramidReductionPermutation = PyramidReductionPermutation {
        is_nearest_reduction: reduction == PyramidReduction::Nearest,
      };
      let create = |label: &'static str, entry: &'static str, layout: &wgpu::BindGroupLayout| {
        source.get_compute_pipeline(
          &ComputePipelineDescription::new(label, "frame/pyramid", entry)
            .with_permutation(&permutation)
            .with_bind_group_layouts(&[Some(layout)]),
        )
      };
      let (from_depth, from_level): (&'static str, &'static str) = match reduction {
        PyramidReduction::Farthest => ("farthest depth tiles", "farthest level tiles"),
        PyramidReduction::Nearest => ("nearest depth tiles", "nearest level tiles"),
      };

      Ok(PyramidReductionPipelines {
        from_depth: create(from_depth, "cs_reduce_depth_tiles", depth_layout)?,
        from_level: create(from_level, "cs_reduce_level_tiles", level_layout)?,
      })
    };
    let [farthest, nearest] = PyramidReduction::ALL.map(reduction);

    Ok(DepthPyramidPipelines {
      reductions: [farthest?, nearest?],
      cover: [
        cover("cs_reduce_cover", cover_layout)?,
        cover("cs_reduce_cover_level", cover_level_layout)?,
      ],
    })
  }
}
