use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::PipelineCache;
use xrf_renderer_features::{FeaturePasses, GridPass, LevelPasses, PipelineSource, ShaderLibrary};
use xrf_renderer_scene::{GpuContext, ReadbackPool, TextureCache, TextureStreamer, WeatherTextureCache};

use crate::thread::gpu::gpu_build_inputs::GpuBuildInputs;
use crate::thread::gpu::persistent_pipeline_cache::PersistentPipelineCache;

/// GPU objects used by frames, apart from `WindowSurfaces`, dropped together when the GPU stops or is lost.
pub(crate) struct GpuState {
  pub context: GpuContext,
  /// All textures sampled by any viewport, each uploaded once.
  pub textures: TextureCache,
  /// Streamer of the levels' textures among them.
  pub texture_streamer: TextureStreamer,
  /// Sky and cloud textures of the weather, reference-counted by the viewports that use them.
  pub weather_textures: WeatherTextureCache,
  /// Pipelines of the feature units, created once and dropped on a shader reload.
  pub pipelines: Arc<PipelineCache>,
  /// Passes of every feature, shared by all views.
  pub passes: FeaturePasses,
  /// Buffers for frame-sized readbacks: captures, screenshots, sequences and recordings.
  pub readbacks: ReadbackPool,
  /// Grid pass per target format.
  grids: HashMap<wgpu::TextureFormat, GridPass>,
  /// Grid pass build failures per format, retried only after a shader reload.
  grid_failures: HashMap<wgpu::TextureFormat, String>,
  /// Saves `pipelines` for the next start, on a loader thread while frames are drawn.
  pub persistent_pipelines: Arc<PersistentPipelineCache>,
}

impl GpuState {
  /// Builds every pass on `context`'s device from `inputs`, creating pipelines through `persistent_pipelines`.
  ///
  /// # Errors
  ///
  /// Returns an error when a pass's shaders fail to compose or compile.
  pub(crate) fn new(
    context: GpuContext,
    persistent_pipelines: PersistentPipelineCache,
    inputs: GpuBuildInputs<'_>,
  ) -> XrfResult<Self> {
    let GpuBuildInputs {
      shaders,
      workers,
      derived_data,
    } = inputs;
    let pipelines: Arc<PipelineCache> = Arc::clone(&persistent_pipelines.cache);
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
    let textures: TextureCache =
      TextureCache::new(device, queue, workers).with_derived_data_cache(derived_data.cloned());
    let source: PipelineSource<'_> = PipelineSource {
      cache: &pipelines,
      device,
      shaders,
    };

    let state: Self = Self {
      passes: FeaturePasses::new(source, queue, textures.get_layout())?,
      weather_textures: WeatherTextureCache::new(queue, workers, textures.get_uploads()),
      readbacks: ReadbackPool::new(device.clone()),
      grids: HashMap::new(),
      grid_failures: HashMap::new(),
      pipelines,
      textures,
      texture_streamer: TextureStreamer::default(),
      context,
      persistent_pipelines: Arc::new(persistent_pipelines),
    };

    // A first start is the slow one, so what it built is saved even if no level is ever drawn.
    if state.persistent_pipelines.is_unsaved() {
      state.persistent_pipelines.save();
    }

    Ok(state)
  }

  /// Returns the pipeline source for feature units, built from `shaders`.
  pub(crate) fn get_pipeline_source<'a>(&'a self, shaders: &'a ShaderLibrary) -> PipelineSource<'a> {
    PipelineSource {
      cache: &self.pipelines,
      device: &self.context.device,
      shaders,
    }
  }

  /// Returns whether the views have every texture mip they need, bound for their draws.
  pub(crate) fn is_streaming_settled(&self) -> bool {
    self.texture_streamer.is_settled(&self.textures)
  }

  /// Builds the grid pass for `format` if needed.
  ///
  /// # Errors
  ///
  /// Returns an error when its shader fails to compose or compile; the error repeats until a shader reload.
  pub(crate) fn ensure_grid(&mut self, shaders: &ShaderLibrary, format: wgpu::TextureFormat) -> XrfResult {
    if self.grids.contains_key(&format) {
      return Ok(());
    }

    if !self.grid_failures.contains_key(&format) {
      let source: PipelineSource<'_> = self.get_pipeline_source(shaders);

      match GridPass::new(source, &self.passes.view_layout, format) {
        Ok(grid) => {
          self.grids.insert(format, grid);

          return Ok(());
        }
        Err(error) => {
          self.grid_failures.insert(format, error.to_string());
        }
      }
    }

    // The error is the same every frame, so a log that skips repeats writes it once.
    let reason: &str = self.grid_failures.get(&format).map_or("", String::as_str);

    Err(XrfError::internal(format!("The grid cannot be built: {reason}")))
  }

  /// Returns the grid pass for `format` once [`GpuState::ensure_grid`] built it.
  pub(crate) fn get_grid(&self, format: wgpu::TextureFormat) -> Option<&GridPass> {
    self.grids.get(&format)
  }

  pub(crate) fn get_level_passes<'a>(&'a self, shaders: &'a ShaderLibrary) -> LevelPasses<'a> {
    self.passes.get_level_passes(self.get_pipeline_source(shaders))
  }

  /// Rebuilds the pipelines depending on the reloaded modules in `changed`, and retries failed grids.
  pub(crate) fn refresh(&mut self, shaders: &ShaderLibrary, changed: &[&str]) {
    for module in shaders.list_dependents(changed) {
      self.pipelines.invalidate_module(module);
    }

    self.grid_failures.clear();

    let device: &wgpu::Device = &self.context.device;
    let source: PipelineSource<'_> = PipelineSource {
      cache: &self.pipelines,
      device,
      shaders,
    };

    for grid in self.grids.values_mut() {
      grid.refresh(source);
    }

    self.passes.refresh(source);
  }
}
