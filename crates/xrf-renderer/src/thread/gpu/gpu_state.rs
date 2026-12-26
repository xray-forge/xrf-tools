use std::sync::Arc;

use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::{PassParameters, PipelineCache};

use crate::context::gpu_context::GpuContext;
use crate::feature::effects::effect_passes::EffectPasses;
use crate::feature::image::image_passes::ImagePasses;
use crate::feature::image::present::present_pass::PresentPass;
use crate::feature::lighting::lighting_passes::LightingPasses;
use crate::feature::scene::scene_passes::ScenePasses;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::tracing::tracing_passes::TracingPasses;
use crate::feature::weather::sky::sky_bindings::SkyBindings;
use crate::feature::weather::weather_passes::WeatherPasses;
use crate::frame::readback::pool::readback_pool::ReadbackPool;
use crate::pass::build::pass_build::PassBuild;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::level_passes::LevelPasses;
use crate::pass::stand_ins::StandIns;
use crate::pass::view::view_binding::ViewBinding;
use crate::pass::window::backdrop_pass::BackdropPass;
use crate::pass::window::grid_pass::GridPass;
use crate::pass::window::overlay_pass::OverlayPass;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::shader::shader_library::ShaderLibrary;
use crate::thread::gpu::gpu_sources::GpuSources;
use crate::thread::gpu::kept_pipelines::KeptPipelines;

/// GPU objects used by frames, apart from `WindowSurfaces`, dropped together when the GPU stops or is lost.
pub(crate) struct GpuState {
  pub context: GpuContext,
  pub view_layout: wgpu::BindGroupLayout,
  /// All textures sampled by any viewport, each uploaded once.
  pub textures: TextureCache,
  /// Sky and cloud textures of the weather, reference-counted by the viewports that use them.
  pub weather_textures: WeatherTextureCache,
  /// Sky textures bound by the lit and traced passes.
  pub sky: SkyBindings,
  /// Placeholder resources for textures the frame does not draw.
  stand_ins: StandIns,
  /// Pipelines of the feature units, created once and dropped on a shader reload.
  pub pipelines: Arc<PipelineCache>,
  /// Passes of a level frame, shared by all views.
  pub scene: ScenePasses,
  pub lighting: LightingPasses,
  pub tracing: TracingPasses,
  pub weather: WeatherPasses,
  pub effects: EffectPasses,
  pub image: ImagePasses,
  /// Pass that places each viewport's picture into its window rectangle.
  pub present: PresentPass,
  /// Page backdrop drawn under every window's viewports.
  pub backdrop: BackdropPass,
  pub overlay: OverlayPass,
  /// Buffers for frame-sized readbacks: captures, screenshots, sequences and recordings.
  pub readbacks: ReadbackPool,
  /// Grid pass per target format.
  grids: HashMap<wgpu::TextureFormat, GridPass>,
  /// Grid pass build failures per format, retried only after a shader reload.
  grid_failures: HashMap<wgpu::TextureFormat, String>,
  /// Driver pipeline cache key for this adapter and driver; `None` when the backend has no such cache.
  driver_cache_key: Option<DerivedDataKey>,
  /// Size in bytes of the saved cache; only a larger one is written.
  driver_cache_kept: usize,
}

impl GpuState {
  /// Builds every pass on `context`'s device from `sources`, creating pipelines through `kept`.
  ///
  /// # Errors
  ///
  /// Returns an error when a pass's shaders fail to compose or compile.
  pub(crate) fn new(context: GpuContext, kept: KeptPipelines, sources: GpuSources<'_>) -> XrfResult<Self> {
    let GpuSources {
      shaders,
      workers,
      derived_data,
    } = sources;
    let KeptPipelines {
      cache: pipelines,
      key: cache_key,
      kept,
    } = kept;
    let device: &wgpu::Device = &context.device;
    let view_layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
    let textures: TextureCache =
      TextureCache::new(device, &context.queue, workers).with_derived_data_cache(derived_data.cloned());
    let sky: SkyBindings = SkyBindings::new(device);
    let stand_ins: StandIns = StandIns::new(device);
    // Bind group layout of the clusters in every static draw, created from the draws' own parameters.
    let scene_layout: wgpu::BindGroupLayout = StaticDrawParameters::create_layout(device);
    // All stages build their passes in parallel from cloned handles; the state takes the device, layouts and caches
    // once every pass is built.
    let (device, queue): (wgpu::Device, wgpu::Queue) = (context.device.clone(), context.queue.clone());
    let cache: Arc<PipelineCache> = Arc::clone(&pipelines);
    let (view, scene, texture, sky_layout, nothing) = (
      view_layout.clone(),
      scene_layout,
      textures.get_layout().clone(),
      sky.get_layout().clone(),
      stand_ins.flat.clone(),
    );
    let source: PipelineSource<'_> = PipelineSource {
      cache: &cache,
      device: &device,
      shaders,
    };
    let build: PassBuild<'_> = PassBuild {
      source,
      queue: &queue,
      view: &view,
      scene: &scene,
      texture: &texture,
      sky: &sky_layout,
      nothing: &nothing,
    };

    let mut state: Self = std::thread::scope(|threads| -> XrfResult<Self> {
      let scene = threads.spawn(move || ScenePasses::new(build));
      let lighting = threads.spawn(move || LightingPasses::new(build));
      let tracing = threads.spawn(move || TracingPasses::new(build));
      let weather = threads.spawn(move || WeatherPasses::new(build));
      let effects = threads.spawn(move || EffectPasses::new(build));
      let image = threads.spawn(move || ImagePasses::new(build));

      Ok(Self {
        scene: PassBuild::join(scene)?,
        lighting: PassBuild::join(lighting)?,
        tracing: PassBuild::join(tracing)?,
        weather: PassBuild::join(weather)?,
        effects: PassBuild::join(effects)?,
        image: PassBuild::join(image)?,
        present: PresentPass::new(source, &view),
        backdrop: BackdropPass::new(source),
        overlay: OverlayPass::new(&queue, source, &view),
        weather_textures: WeatherTextureCache::new(&device, &queue, workers),
        readbacks: ReadbackPool::new(device.clone()),
        grids: HashMap::new(),
        grid_failures: HashMap::new(),
        pipelines,
        sky,
        stand_ins,
        textures,
        view_layout,
        context,
        driver_cache_key: None,
        driver_cache_kept: 0,
      })
    })?;

    state
      .get_pipeline_source(shaders)
      .warm(&state.image.mip_chain_bloom.describe_pipelines())?;

    state.driver_cache_key = cache_key;
    state.driver_cache_kept = kept;
    state.save_driver_cache(derived_data.map(Arc::as_ref));

    Ok(state)
  }

  /// Saves the driver's pipelines for the next start when there are more than were saved before.
  ///
  /// Composition, grids and feature units create pipelines on demand, so the cache keeps growing after the start.
  pub(crate) fn save_driver_cache(&mut self, derived_data: Option<&dyn DerivedDataCache>) {
    let (Some(derived_data), Some(key)) = (derived_data, self.driver_cache_key) else {
      return;
    };
    let Some(data) = self.pipelines.get_driver_data() else {
      return;
    };

    if data.len() > self.driver_cache_kept {
      derived_data.put(key, &data);
      self.driver_cache_kept = data.len();
    }
  }

  /// Returns the pipeline source for feature units, built from `shaders`.
  pub(crate) fn get_pipeline_source<'a>(&'a self, shaders: &'a ShaderLibrary) -> PipelineSource<'a> {
    PipelineSource {
      cache: &self.pipelines,
      device: &self.context.device,
      shaders,
    }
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

      match GridPass::new(source, &self.view_layout, format) {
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
    LevelPasses {
      pipelines: self.get_pipeline_source(shaders),
      sky: &self.sky,
      stand_ins: &self.stand_ins,
      scene: &self.scene,
      lighting: &self.lighting,
      tracing: &self.tracing,
      weather: &self.weather,
      effects: &self.effects,
      image: &self.image,
    }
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

    self.scene.refresh(source);
    self.lighting.refresh(source);
    self.tracing.refresh(source);
    self.weather.refresh(source);
    self.effects.refresh(source);
    self.image.refresh(source);
    self.present.refresh(source);
    self.backdrop.refresh(source);
    self.overlay.refresh(source);
  }
}
