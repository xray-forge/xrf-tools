#![expect(
  unsafe_code,
  reason = "opts into wgpu's experimental ray queries, which wgpu marks unsafe"
)]

#[cfg(not(target_vendor = "apple"))]
use std::ffi::CStr;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use xrf_dlss::{Dlss, DlssInstance, DlssTask};
use xrf_error::{XrfError, XrfResult};
#[cfg(not(target_vendor = "apple"))]
use xrf_reflex::Reflex;
use xrf_renderer_contract::{RenderBackend, RenderBackendAvailability, RenderGpuDescription};
#[cfg(not(target_vendor = "apple"))]
use xrf_renderer_core::VulkanDevices;
use xrf_renderer_core::{GpuAdapters, GpuInstanceFlags, GpuInstances, RenderGpu};

use crate::context::gpu_instance_use::GpuInstanceUse;
use crate::context::gpu_libraries::GpuLibraries;
use crate::context::gpu_removal::GpuRemoval;
use crate::context::gpu_requirements::{
  OPTIONAL_FEATURES, REQUIRED_FEATURES, REQUIRED_STORAGE_TEXTURES_PER_STAGE, can_trace, can_write_in_place,
  get_missing_features, get_ray_query_features, get_required_limits, has_required_limits,
};
use crate::context::library_versions::read_file_version;
use crate::frame::targets::view_targets::ViewTargets;

mod gpu_context_report;

/// Process-wide GPU, owned by the render thread. Clones share the device, so another thread can build passes while the
/// render thread draws.
#[derive(Clone)]
pub(crate) struct GpuContext {
  pub instance: wgpu::Instance,
  pub adapter: wgpu::Adapter,
  pub device: wgpu::Device,
  pub queue: wgpu::Queue,
  pub backend: RenderBackend,
  /// Adapter name, as shown in reports.
  pub adapter_name: String,
  /// Driver and its version, as shown in reports; `None` when the API reports neither.
  pub driver: Option<String>,
  /// GPU in use.
  pub gpu: RenderGpu,
  /// DLSS, where the build and the GPU support it (an RTX GPU on Vulkan or D3D12). It starts in the background, and the
  /// first frame that needs it waits for it.
  pub dlss: Arc<DlssTask>,
  /// Reason the device was lost, once it is.
  lost: Arc<OnceLock<String>>,
}

impl GpuContext {
  /// DXC library, which D3D12 needs for shader model 6 and ray queries; the FXC compiler built into Windows stops at
  /// 5.1.
  pub(crate) const DXC_LIBRARY: &'static str = "dxcompiler.dll";
  /// Size in bytes of the allocator's memory blocks; a larger resource gets its own block.
  ///
  /// Small blocks limit the memory lost to holes left by streamed textures.
  pub(crate) const MEMORY_BLOCK: u64 = 16 * 1024 * 1024;

  /// Starts a hardware GPU on a backend: `gpu` if the backend has it, otherwise the backend's automatic choice.
  ///
  /// D3D12 compiles shaders with the DXC library from `libraries` when it loads, and DLSS loads its runtime library
  /// from the directory given there.
  ///
  /// # Errors
  ///
  /// Returns an error when the backend has no adapter, the adapter lacks a required feature, or its device cannot be
  /// created.
  pub(crate) fn create(backend: RenderBackend, gpu: Option<RenderGpu>, libraries: GpuLibraries<'_>) -> XrfResult<Self> {
    Self::create_with(backend, gpu, GpuInstanceUse::Hardware, libraries)
  }

  /// Starts the GPU on the first backend of `RenderBackend::list_tried` that works, beginning with the requested one.
  ///
  /// # Errors
  ///
  /// Returns an error with every backend's reason when none starts.
  pub(crate) fn create_preferred(
    asked: Option<RenderBackend>,
    gpu: Option<RenderGpu>,
    libraries: GpuLibraries<'_>,
  ) -> XrfResult<Self> {
    let mut findings: Vec<String> = Vec::new();

    for backend in RenderBackend::list_tried(asked) {
      match Self::create(backend, gpu, libraries) {
        Ok(context) => {
          if !findings.is_empty() {
            log::warn!("Renderer fell back to {}: {}", backend.get_label(), findings.join("; "));
          }

          return Ok(context);
        }
        Err(error) => findings.push(format!("{}: {error}", backend.get_label())),
      }
    }

    Err(XrfError::internal(format!(
      "No graphics backend starts: {}",
      findings.join("; ")
    )))
  }

  /// Probes a backend for hardware GPUs with the features the renderer needs, without creating a device.
  pub(crate) fn probe(backend: RenderBackend) -> RenderBackendAvailability {
    let is_forced: bool = RenderBackend::get_forced() == Some(backend);

    match Self::list_gpus(backend) {
      Ok(gpus) => RenderBackendAvailability {
        backend,
        gpus,
        reason: None,
        is_forced,
      },
      Err(error) => RenderBackendAvailability {
        backend,
        gpus: Vec::new(),
        reason: Some(error.to_string()),
        is_forced,
      },
    }
  }

  /// Starts the GPU for drawing without a window, falling back to a software adapter (WARP on D3D12) when there is no
  /// hardware one.
  ///
  /// # Errors
  ///
  /// Returns an error when neither a hardware nor a software adapter has the required features.
  #[cfg(test)]
  pub(crate) fn create_headless(backend: RenderBackend, dxc: Option<&Path>) -> XrfResult<Self> {
    let libraries: GpuLibraries<'_> = GpuLibraries { dxc, dlss: None };

    Self::create_with(backend, None, GpuInstanceUse::Hardware, libraries)
      .or_else(|_| Self::create_with(backend, None, GpuInstanceUse::Software, libraries))
  }

  /// Returns whether the device was lost; nothing it created can draw again.
  pub(crate) fn is_lost(&self) -> bool {
    self.lost.get().is_some()
  }

  /// Returns whether the device works, by the driver's word too: wgpu notices a removal only at the next submission.
  pub(crate) fn is_working(&self) -> bool {
    !self.is_lost() && GpuRemoval::describe(&self.device).is_none()
  }

  /// Loses the device on purpose. Direct3D 12 removes it as after a hang, and any other API has it destroyed.
  ///
  /// A software adapter finishes its work first: Direct3D's (WARP) draws on after its removal, and crashes once what it
  /// draws with is released.
  pub(crate) fn lose(&self) {
    if self.adapter.get_info().device_type == wgpu::DeviceType::Cpu {
      let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    if !GpuRemoval::remove(&self.device) {
      self.device.destroy();
    }
  }

  /// Describes why the device was lost, as wgpu and the driver tell it, or returns `None` while it works.
  pub(crate) fn describe_loss(&self) -> Option<String> {
    let reason: &str = self.lost.get()?;

    Some(match GpuRemoval::describe(&self.device) {
      Some(removal) => format!("{reason}, {removal}"),
      None => String::from(reason),
    })
  }

  /// Returns a backend's hardware GPUs that have the required features, its automatic choice first.
  fn list_gpus(backend: RenderBackend) -> XrfResult<Vec<RenderGpuDescription>> {
    let instance: DlssInstance = Self::create_instance(backend, GpuInstanceUse::Listing, GpuLibraries::default());
    let automatic: Option<wgpu::Adapter> =
      Self::request_automatic(&instance.instance, backend, GpuInstanceUse::Listing).ok();
    let listed: Vec<wgpu::Adapter> = pollster::block_on(instance.instance.enumerate_adapters(backend.to_backends()));
    let mut gpus: Vec<RenderGpuDescription> = Vec::new();
    let mut findings: Vec<String> = Vec::new();

    for adapter in automatic.into_iter().chain(listed) {
      let info: wgpu::AdapterInfo = adapter.get_info();

      if info.device_type == wgpu::DeviceType::Cpu || gpus.iter().any(|it| it.gpu == RenderGpu::of(&info)) {
        continue;
      }

      match Self::check_adapter(&adapter) {
        Ok(info) => gpus.push(RenderGpuDescription::describe(&info)),
        Err(error) => findings.push(error.to_string()),
      }
    }

    match (gpus.is_empty(), findings.is_empty()) {
      (false, _) => Ok(gpus),
      (true, true) => Err(XrfError::internal(format!("No {} adapter", backend.get_label()))),
      (true, false) => Err(XrfError::internal(findings.join("; "))),
    }
  }

  /// Creates a backend instance for `instance_use` with the given `libraries`, ready for DLSS when it draws on
  /// hardware.
  fn create_instance(
    backend: RenderBackend,
    instance_use: GpuInstanceUse,
    GpuLibraries { dxc, dlss }: GpuLibraries<'_>,
  ) -> DlssInstance {
    let mut descriptor: wgpu::InstanceDescriptor = wgpu::InstanceDescriptor::new_without_display_handle();

    descriptor.backends = backend.to_backends();
    descriptor.backend_options.dx12.shader_compiler = match dxc {
      Some(path) => wgpu::Dx12Compiler::DynamicDxc {
        dxc_path: path.to_string_lossy().into_owned(),
      },
      None => wgpu::Dx12Compiler::Fxc,
    };
    descriptor.flags = if cfg!(test) {
      GpuInstanceFlags::read_for_tests()
    } else {
      GpuInstanceFlags::read()
    };

    GpuInstances::create(|| DlssInstance::new(descriptor, instance_use.is_upscaled(), dlss))
  }

  /// Requests the backend's automatic adapter: its high-performance one, or a software one for a software
  /// `instance_use`.
  fn request_automatic(
    instance: &wgpu::Instance,
    backend: RenderBackend,
    instance_use: GpuInstanceUse,
  ) -> XrfResult<wgpu::Adapter> {
    GpuAdapters::request_automatic(instance, instance_use.is_fallback())
      .map_err(|error| XrfError::internal(format!("No {} adapter: {error}", backend.get_label())))
  }

  /// Creates a backend instance and picks its adapter.
  ///
  /// The adapter is the hardware GPU `gpu` when the backend has it with every required feature, otherwise the automatic
  /// one.
  fn request_adapter(
    backend: RenderBackend,
    gpu: Option<RenderGpu>,
    instance_use: GpuInstanceUse,
    libraries: GpuLibraries<'_>,
  ) -> XrfResult<(DlssInstance, wgpu::Adapter)> {
    let instance: DlssInstance = Self::create_instance(backend, instance_use, libraries);

    if let Some(asked) = gpu.filter(|_| !instance_use.is_fallback()) {
      match GpuAdapters::find(&instance.instance, backend.to_backends(), asked, |adapter| {
        Self::check_adapter(adapter).is_ok()
      }) {
        Some(adapter) => return Ok((instance, adapter)),
        None => log::warn!(
          "The chosen GPU ({asked}) cannot draw on {}; drawing on the automatic one",
          backend.get_label()
        ),
      }
    }

    let adapter: wgpu::Adapter = Self::request_automatic(&instance.instance, backend, instance_use)?;

    Ok((instance, adapter))
  }

  /// Opens a device on `adapter`, on Vulkan with the extensions of NVIDIA Reflex and of DLSS where it has them.
  fn open_device(
    instance: &DlssInstance,
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
  ) -> Result<(wgpu::Device, wgpu::Queue), wgpu::RequestDeviceError> {
    #[cfg(not(target_vendor = "apple"))]
    if adapter.get_info().backend == wgpu::Backend::Vulkan {
      let reflex: &[&'static CStr] = Reflex::list_vulkan_extensions();
      let dlss: Vec<&'static CStr> = instance.list_device_extensions(adapter);
      let opened: XrfResult<(wgpu::Device, wgpu::Queue)> = VulkanDevices::open(adapter, descriptor, &[reflex, &dlss])
        .or_else(|error| {
          log::warn!("The Vulkan device opens without DLSS: {error}");

          VulkanDevices::open(adapter, descriptor, &[reflex])
        });

      match opened {
        Ok(opened) => return Ok(opened),
        Err(error) => log::warn!("The Vulkan device opens without Reflex: {error}"),
      }
    }

    #[cfg(target_vendor = "apple")]
    let _ = instance;

    pollster::block_on(adapter.request_device(descriptor))
  }

  /// Returns the adapter's info, or an error when it lacks a required feature or limit.
  fn check_adapter(adapter: &wgpu::Adapter) -> XrfResult<wgpu::AdapterInfo> {
    let info: wgpu::AdapterInfo = adapter.get_info();
    let missing: wgpu::Features = get_missing_features(adapter.features());

    if !missing.is_empty() {
      Err(XrfError::unsupported(format!(
        "The GPU '{}' lacks what the renderer needs: {missing:?}",
        info.name
      )))
    } else if !can_write_in_place(adapter) {
      Err(XrfError::unsupported(format!(
        "The GPU '{}' reads and writes no {:?} texture in one shader, as the renderer blends effects",
        info.name,
        ViewTargets::SCENE
      )))
    } else if !has_required_limits(&adapter.limits()) {
      Err(XrfError::unsupported(format!(
        "The GPU '{}' binds {} storage textures to a shader, the renderer writes {REQUIRED_STORAGE_TEXTURES_PER_STAGE}",
        info.name,
        adapter.limits().max_storage_textures_per_shader_stage
      )))
    } else {
      Ok(info)
    }
  }

  fn create_with(
    backend: RenderBackend,
    gpu: Option<RenderGpu>,
    instance_use: GpuInstanceUse,
    GpuLibraries { dxc, dlss }: GpuLibraries<'_>,
  ) -> XrfResult<Self> {
    let dxc: Option<&Path> = dxc.filter(|_| backend == RenderBackend::D3d12);
    // A DXC library that does not load fails the whole D3D12 backend, so FXC is tried next.
    let (instance, adapter, shader_compiler) =
      match Self::request_adapter(backend, gpu, instance_use, GpuLibraries { dxc, dlss }) {
        Ok((instance, adapter)) => (instance, adapter, dxc.map_or("FXC", |_| "DXC")),
        // If FXC starts, DXC was the cause; if it fails too, the adapter's own error is returned.
        Err(error) if dxc.is_some() => {
          match Self::request_adapter(backend, gpu, instance_use, GpuLibraries { dxc: None, dlss }) {
            Ok((instance, adapter)) => {
              log::warn!("D3D12 compiles with FXC, the DXC library not loading: {error}");

              (instance, adapter, "FXC")
            }
            Err(_) => return Err(error),
          }
        }
        Err(error) => return Err(error),
      };
    let shader_compiler: Option<&'static str> = (backend == RenderBackend::D3d12).then_some(shader_compiler);
    let info: wgpu::AdapterInfo = Self::check_adapter(&adapter)?;
    // File version of the DLSS runtime, for the log.
    let dlss_version: Option<String> =
      dlss.and_then(|directory| read_file_version(&directory.join(Dlss::RUNTIME_LIBRARY)));

    let ray_query: wgpu::Features = get_ray_query_features(adapter.features());
    let (device, queue) = Self::open_device(
      &instance,
      &adapter,
      &wgpu::DeviceDescriptor {
        label: Some("xrf-renderer"),
        required_features: REQUIRED_FEATURES | (OPTIONAL_FEATURES & adapter.features()) | ray_query,
        required_limits: get_required_limits(adapter.limits()),
        experimental_features: if ray_query.is_empty() {
          wgpu::ExperimentalFeatures::disabled()
        } else {
          // SAFETY: ray queries are the only experimental feature requested, and only when the adapter has them;
          // wgpu's own validation stands between them and the driver as for any other feature.
          unsafe { wgpu::ExperimentalFeatures::enabled() }
        },
        memory_hints: wgpu::MemoryHints::Manual {
          suballocated_device_memory_block_size: Self::MEMORY_BLOCK..Self::MEMORY_BLOCK,
        },
        ..Default::default()
      },
    )
    .map_err(|error| XrfError::internal(format!("Failed to start the GPU '{}': {error}", info.name)))?;
    let dlss: DlssTask = instance.start(&adapter, &device, &queue);

    let lost: Arc<OnceLock<String>> = Arc::default();
    let told: Arc<OnceLock<String>> = Arc::clone(&lost);

    device.set_device_lost_callback(move |reason, message| {
      log::error!("GPU device lost ({reason:?}): {message}");

      let _ = told.set(match reason {
        wgpu::DeviceLostReason::Destroyed => String::from("the device was destroyed"),
        wgpu::DeviceLostReason::Unknown => message,
      });
    });
    device.on_uncaptured_error(Arc::new(|error: wgpu::Error| {
      log::error!("GPU error: {error}");
    }));

    let driver: Option<String> = RenderGpuDescription::describe(&info).driver;

    log::info!(
      "Renderer started on '{}' ({}{}, {:?}, driver {}), {}{}",
      info.name,
      backend.get_label(),
      shader_compiler.map(|it| format!(" with {it}")).unwrap_or_default(),
      info.device_type,
      driver.as_deref().unwrap_or("unknown"),
      if can_trace(&device) {
        "tracing rays"
      } else {
        "without ray queries"
      },
      if dlss.is_launched() {
        format!(
          ", with DLSS {}",
          dlss_version.as_deref().unwrap_or("of an unknown version")
        )
      } else {
        String::new()
      }
    );

    Ok(Self {
      gpu: RenderGpu::of(&info),
      adapter_name: info.name,
      driver,
      instance: instance.instance,
      adapter,
      device,
      queue,
      backend,
      dlss: Arc::new(dlss),
      lost,
    })
  }
}
