#![expect(
  unsafe_code,
  reason = "restores the driver's pipeline cache from bytes wgpu cannot fully validate"
)]

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_hash::Crc32;

use crate::device::GpuErrorScopes;
use crate::pipeline::compute_pipeline_description::ComputePipelineDescription;
use crate::pipeline::render_pipeline_description::RenderPipelineDescription;
use crate::pipeline::shader_lines::ShaderLines;
use crate::pipeline::shader_source::ShaderSource;

/// Shader modules by name and pipelines by full description, each made on first request and then reused.
///
/// Invalidating a module, as hot reload does, also drops every pipeline made from it. A module that composes overrides
/// compiles with every runtime check; when it or one of its pipelines fails, the cache logs a warning and uses the
/// shipped source until the module is invalidated.
///
/// Pipelines use the driver's own cache on devices that have one ([`Self::with_driver_cache`]). After
/// [`Self::mark_started`], a pipeline made on first use is counted, because it stalls that frame.
#[derive(Default)]
pub struct PipelineCache {
  modules: Mutex<HashMap<&'static str, wgpu::ShaderModule>>,
  render: Mutex<HashMap<RenderPipelineDescription, wgpu::RenderPipeline>>,
  compute: Mutex<HashMap<ComputePipelineDescription, wgpu::ComputePipeline>>,
  /// Modules compiled from overrides; a pipeline that fails with them is made again from the shipped source.
  overridden: Mutex<HashSet<&'static str>>,
  /// Modules whose overrides failed, using their shipped source until invalidated.
  shipped: Mutex<HashSet<&'static str>>,
  /// Bumped by every invalidation, so pipeline holders know to ask again.
  generation: AtomicU64,
  /// Driver's cache of compiled pipelines, on devices that have one.
  driver: Option<wgpu::PipelineCache>,
  /// One past the generation `mark_started` was called in, or zero before it; only pipelines made in that generation
  /// count as late.
  started: AtomicU64,
  /// Pipelines made after start, before any later invalidation.
  late: AtomicUsize,
}

impl PipelineCache {
  /// Runtime checks compiled into shipped modules: division and ray query guards only.
  ///
  /// Bounds checks and loop bounding are off because the shaders and the hardware's buffer bounds make them redundant,
  /// and they cost every buffer read and loop.
  const RUNTIME_CHECKS: wgpu::ShaderRuntimeChecks = wgpu::ShaderRuntimeChecks {
    bounds_checks: false,
    force_loop_bounding: false,
    ..wgpu::ShaderRuntimeChecks::checked()
  };

  pub fn new() -> Self {
    Self::default()
  }

  /// Creates a cache that uses the driver's own pipeline cache when `device` has `Features::PIPELINE_CACHE`.
  ///
  /// `data` is what [`Self::get_driver_data`] returned in an earlier run. The driver's cache starts empty when the
  /// checksum does not match, which logs a warning, or when wgpu finds the data is from another adapter, driver or
  /// shader compiler.
  pub fn with_driver_cache(device: &wgpu::Device, data: Option<&[u8]>) -> Self {
    let data: Option<&[u8]> = data.and_then(|data| {
      let checked: Option<&[u8]> = Self::read_checked(data);

      if checked.is_none() {
        log::warn!("The driver's kept pipelines do not match their checksum, so every pipeline compiles again");
      }

      checked
    });
    let driver: Option<wgpu::PipelineCache> = device.features().contains(wgpu::Features::PIPELINE_CACHE).then(|| {
      // SAFETY: the data is what `get_driver_data` returned and its checksum matches, so it is intact; wgpu refuses
      // data of another adapter, driver, shader compiler or size, starting the cache empty instead.
      unsafe {
        device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
          label: Some("pipelines"),
          data,
          fallback: true,
        })
      }
    });

    Self {
      driver,
      ..Self::default()
    }
  }

  /// Returns the driver cache's contents behind a CRC32 checksum, to pass back at the next start.
  ///
  /// Returns `None` on a device without a driver cache.
  pub fn get_driver_data(&self) -> Option<Vec<u8>> {
    self
      .driver
      .as_ref()
      .and_then(wgpu::PipelineCache::get_data)
      .map(|data| Self::prepend_checksum(&data))
  }

  /// Prepends a little-endian CRC32 checksum to the driver's data.
  pub(crate) fn prepend_checksum(data: &[u8]) -> Vec<u8> {
    let mut checked: Vec<u8> = Vec::with_capacity(data.len() + 4);

    checked.extend_from_slice(&Crc32::of(data).to_le_bytes());
    checked.extend_from_slice(data);

    checked
  }

  /// Returns the data behind a `prepend_checksum` checksum, or `None` when it does not match.
  pub(crate) fn read_checked(data: &[u8]) -> Option<&[u8]> {
    let (checksum, data): (&[u8; 4], &[u8]) = data.split_first_chunk::<4>()?;

    (u32::from_le_bytes(*checksum) == Crc32::of(data)).then_some(data)
  }

  /// Returns the number of invalidations; a pipeline obtained before the latest may be stale.
  pub fn get_generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }

  /// Marks the renderer started, after which a newly made pipeline counts as late because it stalls the frame that
  /// needs it.
  ///
  /// Debug builds also log a warning for each. The first invalidation ends the count, since reloaded pipelines are
  /// remade on use. Later calls change nothing.
  pub fn mark_started(&self) {
    if self.started.load(Ordering::Acquire) == 0 {
      let started: u64 = self.get_generation() + 1;
      let _ = self
        .started
        .compare_exchange(0, started, Ordering::AcqRel, Ordering::Acquire);
    }
  }

  /// Returns the number of pipelines made after `mark_started`, before any later invalidation.
  pub fn get_late_count(&self) -> usize {
    self.late.load(Ordering::Acquire)
  }

  /// Counts the pipeline `label`, whose creation began at `making`, when it was made after start.
  fn note_made(&self, label: &str, making: Instant) {
    let started: u64 = self.started.load(Ordering::Acquire);

    if started == 0 || started - 1 != self.get_generation() {
      return;
    }

    self.late.fetch_add(1, Ordering::AcqRel);

    if cfg!(debug_assertions) {
      log::warn!(
        "Pipeline '{label}' was made on first use after start, stalling its frame {:.1} ms: make it at start",
        making.elapsed().as_secs_f64() * 1000.0
      );
    }
  }

  /// Returns the number of render and compute pipelines held.
  pub fn get_pipeline_count(&self) -> usize {
    self.render.lock().unwrap_or_else(PoisonError::into_inner).len()
      + self.compute.lock().unwrap_or_else(PoisonError::into_inner).len()
  }

  /// Returns the render pipeline of `description`, making it on the first request.
  ///
  /// # Errors
  ///
  /// Returns an error when the module cannot be composed or wgpu refuses the module or the pipeline.
  pub fn get_render_pipeline(
    &self,
    device: &wgpu::Device,
    source: &dyn ShaderSource,
    description: &RenderPipelineDescription,
  ) -> XrfResult<wgpu::RenderPipeline> {
    if let Some(pipeline) = self
      .render
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(description)
    {
      return Ok(pipeline.clone());
    }

    let making: Instant = Instant::now();
    let pipeline: wgpu::RenderPipeline = match self.create_render_pipeline(device, source, description) {
      Err(error) if self.is_overridden(description.module) => {
        self.reject_overrides(source, description.module, &error);
        self.create_render_pipeline(device, source, description)?
      }
      created => created?,
    };

    self
      .render
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .insert(description.clone(), pipeline.clone());
    self.note_made(description.label, making);

    Ok(pipeline)
  }

  /// Creates the render pipeline of `description`, compiling its module if needed.
  fn create_render_pipeline(
    &self,
    device: &wgpu::Device,
    source: &dyn ShaderSource,
    description: &RenderPipelineDescription,
  ) -> XrfResult<wgpu::RenderPipeline> {
    xrf_profiler::scope!("create render pipeline", description.label);

    let module: wgpu::ShaderModule = self.get_module(device, source, description.module)?;
    let layout: wgpu::PipelineLayout = Self::create_layout(
      device,
      description.label,
      (&description.bind_group_layouts, description.immediate_size),
    );
    let constants: Vec<(&'static str, f64)> = description.constants.to_wgpu();
    let compilation_options = wgpu::PipelineCompilationOptions {
      constants: &constants,
      ..Default::default()
    };
    let vertex_layouts: Vec<Option<wgpu::VertexBufferLayout<'_>>> = description
      .vertex_layouts
      .iter()
      .map(|layout| Some(layout.to_wgpu()))
      .collect();
    Self::create_checked(device, description.label, || {
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(description.label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
          module: &module,
          entry_point: Some(description.vertex_entry),
          compilation_options: compilation_options.clone(),
          buffers: &vertex_layouts,
        },
        primitive: description.primitive,
        depth_stencil: description.depth_stencil.clone(),
        multisample: description.multisample,
        fragment: description.fragment_entry.map(|entry| wgpu::FragmentState {
          module: &module,
          entry_point: Some(entry),
          compilation_options: compilation_options.clone(),
          targets: &description.targets,
        }),
        multiview_mask: None,
        cache: self.driver.as_ref(),
      })
    })
  }

  /// Returns the compute pipeline of `description`, making it on the first request.
  ///
  /// # Errors
  ///
  /// Returns an error when the module cannot be composed or wgpu refuses the module or the pipeline.
  pub fn get_compute_pipeline(
    &self,
    device: &wgpu::Device,
    source: &dyn ShaderSource,
    description: &ComputePipelineDescription,
  ) -> XrfResult<wgpu::ComputePipeline> {
    if let Some(pipeline) = self
      .compute
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(description)
    {
      return Ok(pipeline.clone());
    }

    let making: Instant = Instant::now();
    let pipeline: wgpu::ComputePipeline = match self.create_compute_pipeline(device, source, description) {
      Err(error) if self.is_overridden(description.module) => {
        self.reject_overrides(source, description.module, &error);
        self.create_compute_pipeline(device, source, description)?
      }
      created => created?,
    };

    self
      .compute
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .insert(description.clone(), pipeline.clone());
    self.note_made(description.label, making);

    Ok(pipeline)
  }

  /// Creates the compute pipeline of `description`, compiling its module if needed.
  fn create_compute_pipeline(
    &self,
    device: &wgpu::Device,
    source: &dyn ShaderSource,
    description: &ComputePipelineDescription,
  ) -> XrfResult<wgpu::ComputePipeline> {
    xrf_profiler::scope!("create compute pipeline", description.label);

    let module: wgpu::ShaderModule = self.get_module(device, source, description.module)?;
    let layout: wgpu::PipelineLayout = Self::create_layout(
      device,
      description.label,
      (&description.bind_group_layouts, description.immediate_size),
    );
    let constants: Vec<(&'static str, f64)> = description.constants.to_wgpu();

    Self::create_checked(device, description.label, || {
      device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(description.label),
        layout: Some(&layout),
        module: &module,
        entry_point: Some(description.entry_point),
        compilation_options: wgpu::PipelineCompilationOptions {
          constants: &constants,
          ..Default::default()
        },
        cache: self.driver.as_ref(),
      })
    })
  }

  /// Makes every described pipeline ahead of use, so none is compiled mid-frame.
  ///
  /// # Errors
  ///
  /// Returns the first pipeline's error; those made before it stay.
  pub fn warm(
    &self,
    device: &wgpu::Device,
    source: &dyn ShaderSource,
    render: &[RenderPipelineDescription],
    compute: &[ComputePipelineDescription],
  ) -> XrfResult {
    for description in render {
      self.get_render_pipeline(device, source, description)?;
    }

    for description in compute {
      self.get_compute_pipeline(device, source, description)?;
    }

    Ok(())
  }

  /// Drops a module and every pipeline made from it, so the next request composes it again.
  pub fn invalidate_module(&self, module: &str) {
    self
      .modules
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .remove(module);
    self
      .render
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .retain(|description, _| description.module != module);
    self
      .compute
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .retain(|description, _| description.module != module);
    self.lock_overridden().remove(module);
    self.lock_shipped().remove(module);
    self.generation.fetch_add(1, Ordering::AcqRel);
  }

  /// Drops every module and pipeline.
  pub fn invalidate_all(&self) {
    self.modules.lock().unwrap_or_else(PoisonError::into_inner).clear();
    self.lock_overridden().clear();
    self.lock_shipped().clear();
    self.render.lock().unwrap_or_else(PoisonError::into_inner).clear();
    self.compute.lock().unwrap_or_else(PoisonError::into_inner).clear();
    self.generation.fetch_add(1, Ordering::AcqRel);
  }

  /// Returns the compiled module `module`, composing and compiling it on the first request.
  ///
  /// # Errors
  ///
  /// Returns an error when the module cannot be composed or wgpu refuses it.
  pub fn get_module(
    &self,
    device: &wgpu::Device,
    source: &dyn ShaderSource,
    module: &'static str,
  ) -> XrfResult<wgpu::ShaderModule> {
    if let Some(compiled) = self.modules.lock().unwrap_or_else(PoisonError::into_inner).get(module) {
      return Ok(compiled.clone());
    }

    xrf_profiler::scope!("compile shader module", module);

    let is_shipped: bool = self.lock_shipped().contains(module);

    if !is_shipped && !source.list_overrides(module).is_empty() {
      match Self::create_overridden(device, &source.compose(module)?, module) {
        Ok(compiled) => {
          self.lock_overridden().insert(module);
          self
            .modules
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(module, compiled.clone());

          return Ok(compiled);
        }
        Err(error) => self.reject_overrides(source, module, &error),
      }
    }

    let code: String = source.compose_shipped(module)?;
    let compiled: wgpu::ShaderModule = Self::create_checked(device, module, || {
      // SAFETY: every shipped module is the renderer's own; overrides compile checked (`create_overridden`). Its loops
      // each end (a counted bound, a float bound a NaN also ends, or a ray query's traversal), and its storage buffers
      // are bound through descriptors, which both backends bound-check in hardware (D3D12's views, Vulkan's robust
      // buffer access), as they do image loads; the dynamic uniforms are read at fixed fields and constant-bounded
      // indices. A texture binding array, which no hardware checks and which is bound only up to the slots handed out,
      // is indexed only by slots the renderer itself wrote into its surface, model and light records from what its
      // texture cache handed out; level data reaches it only as an index into those records, a storage buffer.
      // Workgroup arrays are indexed by the invocation's own index within a workgroup their size, and function-local
      // arrays by vertex and lane counts the renderer draws and dispatches. Division and ray queries stay guarded.
      unsafe {
        device.create_shader_module_trusted(
          wgpu::ShaderModuleDescriptor {
            label: Some(module),
            source: wgpu::ShaderSource::Wgsl(code.as_str().into()),
          },
          Self::RUNTIME_CHECKS,
        )
      }
    })
    // The error names lines of the composed text, so each is annotated with its module and line.
    .map_err(|error| XrfError::invalid(ShaderLines::annotate(&code, &error.to_string())))?;

    self
      .modules
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .insert(module, compiled.clone());

    Ok(compiled)
  }

  /// Compiles a module that composes overrides, keeping every runtime check because they are not the renderer's own
  /// WGSL.
  ///
  /// The error lists the compiler's messages with each overriding file's own line, since the validation error alone
  /// only points at the compilation info.
  fn create_overridden(device: &wgpu::Device, code: &str, module: &str) -> XrfResult<wgpu::ShaderModule> {
    let scope: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let compiled: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some(module),
      source: wgpu::ShaderSource::Wgsl(code.into()),
    });
    let Some(error) = pollster::block_on(scope.pop()) else {
      return Ok(compiled);
    };
    let found: Vec<String> = pollster::block_on(compiled.get_compilation_info())
      .messages
      .iter()
      .map(|message| match message.location {
        Some(place) => format!(
          "{}: {}",
          ShaderLines::name_place(place.line_number, place.line_position),
          message.message
        ),
        None => message.message.clone(),
      })
      .collect();
    let detail: String = if found.is_empty() {
      error.to_string()
    } else {
      found.join("; ")
    };

    Err(XrfError::invalid(format!(
      "'{module}': {}",
      ShaderLines::annotate(code, &detail)
    )))
  }

  /// Returns whether `module` was compiled from overrides.
  fn is_overridden(&self, module: &str) -> bool {
    self.lock_overridden().contains(module)
  }

  /// Switches `module` to its shipped source until it is invalidated, after its overrides failed with `error`.
  fn reject_overrides(&self, source: &dyn ShaderSource, module: &'static str, error: &XrfError) {
    log::warn!(
      "The shader overrides {} fail in '{module}', so it draws from its shipped source: {error}",
      source.list_overrides(module).join(", ")
    );
    self.lock_overridden().remove(module);
    self.lock_shipped().insert(module);
    self
      .modules
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .remove(module);
  }

  fn lock_overridden(&self) -> MutexGuard<'_, HashSet<&'static str>> {
    self.overridden.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn lock_shipped(&self) -> MutexGuard<'_, HashSet<&'static str>> {
    self.shipped.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn create_layout(
    device: &wgpu::Device,
    label: &str,
    (layouts, immediate_size): (&[Option<wgpu::BindGroupLayout>], u32),
  ) -> wgpu::PipelineLayout {
    let layouts: Vec<Option<&wgpu::BindGroupLayout>> = layouts.iter().map(Option::as_ref).collect();

    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some(label),
      bind_group_layouts: &layouts,
      immediate_size,
    })
  }

  /// Runs a creation under error scopes, returning what the GPU refuses as an error naming `label`.
  fn create_checked<T>(device: &wgpu::Device, label: &str, create: impl FnOnce() -> T) -> XrfResult<T> {
    let scopes: GpuErrorScopes = GpuErrorScopes::push(device);
    let created: T = create();

    match scopes.pop() {
      None => Ok(created),
      Some(error) => Err(XrfError::invalid(format!("'{label}': {error}"))),
    }
  }
}
