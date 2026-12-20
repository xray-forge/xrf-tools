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

use crate::pipeline::compute_pipeline_description::ComputePipelineDescription;
use crate::pipeline::render_pipeline_description::RenderPipelineDescription;
use crate::pipeline::shader_lines::ShaderLines;
use crate::pipeline::shader_source::ShaderSource;

/// The shader modules and pipelines a renderer has made, kept by what they were made from: a module by name, a
/// pipeline by its whole description, permutation and bind group layouts included. Asked for one it has, it hands it
/// back; asked for one it lacks, it makes it, so precompiling a level's pipelines is asking for them ahead. A module
/// hot reload changed is invalidated with every pipeline made from it. A module composing overrides compiles with
/// every runtime check, and one whose overrides fail, compiling or making a pipeline, falls back to its shipped
/// source. Every pipeline is made with the driver's own pipeline cache where the device keeps one, which a renderer
/// saves and hands back at its next start. Once the renderer marks itself started, a pipeline made on first use is
/// counted, as it stalls the frame asking for it.
#[derive(Default)]
pub struct PipelineCache {
  modules: Mutex<HashMap<&'static str, wgpu::ShaderModule>>,
  render: Mutex<HashMap<RenderPipelineDescription, wgpu::RenderPipeline>>,
  compute: Mutex<HashMap<ComputePipelineDescription, wgpu::ComputePipeline>>,
  /// Modules compiled from overrides, so a pipeline they fail is made again from the shipped source.
  overridden: Mutex<HashSet<&'static str>>,
  /// Modules whose overrides failed, drawn from their shipped source until invalidated.
  shipped: Mutex<HashSet<&'static str>>,
  /// Bumped by every invalidation, so whoever keeps a pipeline it was handed knows to ask again.
  generation: AtomicU64,
  /// The driver's cache of compiled pipelines, where the device keeps one.
  driver: Option<wgpu::PipelineCache>,
  /// One past the generation `mark_started` was called at, none before: a pipeline made later in that generation was
  /// made on first use, after start.
  started: AtomicU64,
  /// Pipelines made after start, before any invalidation since.
  late: AtomicUsize,
}

impl PipelineCache {
  /// The checks compiled into every module: none on indexing or loop counts, which the shaders and the hardware's own
  /// buffer bounds make redundant and which cost every buffer read and loop, the guards on division and ray queries
  /// kept.
  const RUNTIME_CHECKS: wgpu::ShaderRuntimeChecks = wgpu::ShaderRuntimeChecks {
    bounds_checks: false,
    force_loop_bounding: false,
    ..wgpu::ShaderRuntimeChecks::checked()
  };

  pub fn new() -> Self {
    Self::default()
  }

  /// A cache whose pipelines are made with a driver cache where `device` keeps one, started from `data` that
  /// `get_driver_data` answered for the same adapter and driver before; data whose checksum does not hold starts it
  /// empty.
  pub fn with_driver_cache(device: &wgpu::Device, data: Option<&[u8]>) -> Self {
    let data: Option<&[u8]> = data.and_then(|data| {
      let checked: Option<&[u8]> = Self::read_checked(data);

      if checked.is_none() {
        log::warn!("The driver's kept pipelines do not match their checksum, so every pipeline compiles again");
      }

      checked
    });
    let driver: Option<wgpu::PipelineCache> = device.features().contains(wgpu::Features::PIPELINE_CACHE).then(|| {
      // SAFETY: the data is what `get_driver_data` answered, its checksum holding, so it is intact; wgpu refuses data
      // of another adapter, driver or size, starting the cache empty in its place.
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

  /// What the driver's cache holds behind its checksum, to hand back at the next start; none where the device keeps
  /// none.
  pub fn get_driver_data(&self) -> Option<Vec<u8>> {
    self
      .driver
      .as_ref()
      .and_then(wgpu::PipelineCache::get_data)
      .map(|data| Self::prepend_checksum(&data))
  }

  /// The driver's data behind its checksum.
  pub(crate) fn prepend_checksum(data: &[u8]) -> Vec<u8> {
    let mut checked: Vec<u8> = Vec::with_capacity(data.len() + 4);

    checked.extend_from_slice(&Crc32::of(data).to_le_bytes());
    checked.extend_from_slice(data);

    checked
  }

  /// The driver's data behind a checksum `prepend_checksum` wrote, where the checksum holds.
  pub(crate) fn read_checked(data: &[u8]) -> Option<&[u8]> {
    let (checksum, data): (&[u8; 4], &[u8]) = data.split_first_chunk::<4>()?;

    (u32::from_le_bytes(*checksum) == Crc32::of(data)).then_some(data)
  }

  /// How many invalidations the cache has had: a pipeline handed out before the latest may be stale.
  pub fn get_generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }

  /// Marks the renderer started: every pipeline a frame draws with is made by now, so one made later stalls the frame
  /// that first asks for it. Each is counted, and logged as a warning in debug builds. An invalidation ends the count,
  /// as a reloaded module's pipelines are made again on use. Later marks change nothing.
  pub fn mark_started(&self) {
    if self.started.load(Ordering::Acquire) == 0 {
      let started: u64 = self.get_generation() + 1;
      let _ = self
        .started
        .compare_exchange(0, started, Ordering::AcqRel, Ordering::Acquire);
    }
  }

  /// How many pipelines were made after `mark_started`, before any invalidation since.
  pub fn get_late_count(&self) -> usize {
    self.late.load(Ordering::Acquire)
  }

  /// Counts the pipeline `label` names, made from `making` on, when it was made after start.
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

  /// Pipelines held, render and compute.
  pub fn get_pipeline_count(&self) -> usize {
    self.render.lock().unwrap_or_else(PoisonError::into_inner).len()
      + self.compute.lock().unwrap_or_else(PoisonError::into_inner).len()
  }

  /// The render pipeline `description` describes, made once.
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

  /// Makes the render pipeline `description` describes from its module, compiled once.
  fn create_render_pipeline(
    &self,
    device: &wgpu::Device,
    source: &dyn ShaderSource,
    description: &RenderPipelineDescription,
  ) -> XrfResult<wgpu::RenderPipeline> {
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

  /// The compute pipeline `description` describes, made once.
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

  /// Makes the compute pipeline `description` describes from its module, compiled once.
  fn create_compute_pipeline(
    &self,
    device: &wgpu::Device,
    source: &dyn ShaderSource,
    description: &ComputePipelineDescription,
  ) -> XrfResult<wgpu::ComputePipeline> {
    let module: wgpu::ShaderModule = self.get_module(device, source, description.module)?;
    let layout: wgpu::PipelineLayout =
      Self::create_layout(device, description.label, (&description.bind_group_layouts, 0));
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

  /// Makes every pipeline described ahead of the frames that draw with them, so none is compiled mid-frame.
  ///
  /// # Errors
  ///
  /// Returns the first pipeline's error; those before it stay made.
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

  /// Forgets a module and every pipeline made from it, so the next ask composes it afresh.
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

  /// Forgets every module and pipeline.
  pub fn invalidate_all(&self) {
    self.modules.lock().unwrap_or_else(PoisonError::into_inner).clear();
    self.lock_overridden().clear();
    self.lock_shipped().clear();
    self.render.lock().unwrap_or_else(PoisonError::into_inner).clear();
    self.compute.lock().unwrap_or_else(PoisonError::into_inner).clear();
    self.generation.fetch_add(1, Ordering::AcqRel);
  }

  /// The module `module` names, composed and compiled once.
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
      // SAFETY: every shipped module is the renderer's own; overrides compile checked (`create_overridden`). Its
      // loops each end (a counted bound, a float bound a NaN also ends, or a ray query's traversal), and its storage
      // buffers are bound through descriptors, which both backends bound-check in hardware (D3D12's views, Vulkan's robust buffer access), as they do image loads; the dynamic
      // uniforms are read at fixed fields and constant-bounded indices. A texture binding array, which no hardware
      // checks and which is bound only up to the slots handed out, is indexed only by slots the renderer itself wrote
      // into its surface, model and light records from what its texture cache handed out; level data reaches it only
      // as an index into those records, a storage buffer. Workgroup arrays are indexed by the invocation's own index
      // within a workgroup their size, and function-local arrays by vertex and lane counts the renderer draws and
      // dispatches. Division and ray queries stay guarded.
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
    // An error names lines of the composed text: each is told back as the module and line it came from.
    .map_err(|error| XrfError::invalid(ShaderLines::annotate(&code, &error.to_string())))?;

    self
      .modules
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .insert(module, compiled.clone());

    Ok(compiled)
  }

  /// Compiles a module that composes overrides. They are not the renderer's own, so every runtime check stays. A
  /// failure names what the compiler found and where, told back as the overriding file's own line, since the
  /// validation error alone only points at the compilation info.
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

  /// Whether `module` was compiled from overrides.
  fn is_overridden(&self, module: &str) -> bool {
    self.lock_overridden().contains(module)
  }

  /// Draws `module` from its shipped source until it is invalidated, since its overrides failed with `error`.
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

  /// Runs a creation under a validation scope, so what wgpu refuses is an error rather than a later failure.
  fn create_checked<T>(device: &wgpu::Device, label: &str, create: impl FnOnce() -> T) -> XrfResult<T> {
    let scope: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let created: T = create();

    match pollster::block_on(scope.pop()) {
      None => Ok(created),
      Some(error) => Err(XrfError::invalid(format!("'{label}': {error}"))),
    }
  }
}
