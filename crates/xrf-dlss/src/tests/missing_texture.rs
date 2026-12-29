use std::path::PathBuf;
use std::time::Duration;

use wgpu::{Backend, Backends, TextureFormat, TextureUsages};
use xrf_error::XrfResult;
use xrf_math::glam::Mat4;
use xrf_renderer_core::VulkanDevices;
use xrf_testing::TestSkip;

use crate::dlss::Dlss;
use crate::dlss_instance::DlssInstance;
use crate::dlss_quality::DlssQuality;
use crate::dlss_task::DlssTask;
use crate::reconstruction::dlss_ray_inputs::DlssRayInputs;
use crate::reconstruction::dlss_ray_preset::DlssRayPreset;
use crate::reconstruction::dlss_ray_reconstructor::DlssRayReconstructor;
use crate::reconstruction::dlss_ray_settings::DlssRaySettings;
use crate::upscaler::dlss_inputs::DlssInputs;
use crate::upscaler::dlss_preset::DlssPreset;
use crate::upscaler::dlss_upscaler::DlssUpscaler;
use crate::upscaler::dlss_upscaler_settings::DlssUpscalerSettings;

/// Output size, which DLAA renders at too.
const SIZE: (u32, u32) = (640, 360);

/// Field order matters: the task goes last, because dropping it stops NGX.
struct DlssDevice {
  device: wgpu::Device,
  queue: wgpu::Queue,
  task: DlssTask,
}

impl DlssDevice {
  /// Returns `None` with a message when the machine has no DLSS on `backend`.
  fn start(backend: Backend) -> Option<Self> {
    let runtime: PathBuf = PathBuf::from(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/../../.sdks/dlss/lib/Windows_x86_64/rel"
    ));
    let mut descriptor: wgpu::InstanceDescriptor = wgpu::InstanceDescriptor::new_without_display_handle();

    descriptor.backends = Backends::from(backend);

    let instance: DlssInstance = DlssInstance::new(descriptor, true, Some(&runtime));
    let adapter: Option<wgpu::Adapter> =
      pollster::block_on(instance.instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
      }))
      .ok();
    let started: Option<Self> = adapter
      .and_then(|adapter| {
        let descriptor: wgpu::DeviceDescriptor<'_> = wgpu::DeviceDescriptor::default();
        let (device, queue) = if backend == Backend::Vulkan {
          VulkanDevices::open(&adapter, &descriptor, &[&instance.list_device_extensions(&adapter)]).ok()
        } else {
          pollster::block_on(adapter.request_device(&descriptor)).ok()
        }?;

        Some(Self {
          task: instance.start(&adapter, &device, &queue),
          device,
          queue,
        })
      })
      .filter(|started| started.task.get().is_some());

    if started.is_none() {
      TestSkip::report(format_args!("no DLSS on {backend}"));
    }

    started
  }

  fn get_dlss(&self) -> &Dlss {
    self.task.get().expect("DLSS started")
  }

  fn create_view(&self, format: TextureFormat, usage: TextureUsages) -> wgpu::TextureView {
    self
      .device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some("dlss test"),
        size: wgpu::Extent3d {
          width: SIZE.0,
          height: SIZE.1,
          depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: usage | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
      })
      .create_view(&wgpu::TextureViewDescriptor::default())
  }

  fn create_input(&self, format: TextureFormat) -> wgpu::TextureView {
    self.create_view(format, TextureUsages::RENDER_ATTACHMENT)
  }

  fn create_output(&self) -> wgpu::TextureView {
    self.create_view(TextureFormat::Rgba16Float, TextureUsages::STORAGE_BINDING)
  }

  /// Submits what `record` recorded and returns whether it succeeded; wgpu must refuse nothing either way.
  fn submit(&self, record: impl FnOnce(&mut wgpu::CommandEncoder) -> XrfResult<wgpu::CommandBuffer>) -> bool {
    let scope: wgpu::ErrorScopeGuard = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut encoder: wgpu::CommandEncoder = self
      .device
      .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    let recorded: Option<wgpu::CommandBuffer> = record(&mut encoder).ok();
    let is_recorded: bool = recorded.is_some();

    self.queue.submit([encoder.finish()].into_iter().chain(recorded));

    let refused: Option<wgpu::Error> = pollster::block_on(scope.pop());

    assert!(refused.is_none(), "wgpu refused the frame: {refused:?}");

    is_recorded
  }

  fn check_upscaler(&self) {
    let upscaler: DlssUpscaler = self
      .get_dlss()
      .create_upscaler(DlssUpscalerSettings {
        output: SIZE,
        quality: DlssQuality::Native,
        preset: DlssPreset::Default,
        is_hdr: true,
      })
      .expect("an upscaler");
    let inputs: [wgpu::TextureView; 3] = [
      self.create_input(TextureFormat::Rgba16Float),
      self.create_input(TextureFormat::Depth32Float),
      self.create_input(TextureFormat::Rg16Float),
    ];
    let (output, missing): (wgpu::TextureView, wgpu::TextureView) = (self.create_output(), self.create_output());
    let upscale = |output: &wgpu::TextureView| {
      self.submit(|encoder| {
        upscaler.record(
          encoder,
          &DlssInputs {
            color: &inputs[0],
            depth: &inputs[1],
            motion: &inputs[2],
            motion_scale: [1.0; 2],
            jitter: [0.0; 2],
            render: SIZE,
            output,
            is_reset: true,
            frame_time: Duration::from_millis(16),
            pre_exposure: 1.0,
          },
        )
      })
    };

    missing.texture().destroy();

    assert!(upscale(&output), "a whole frame");
    assert!(!upscale(&missing), "a missing output");
    assert!(upscale(&output), "the next whole frame");
  }

  /// Covers an optional input too: one given but missing must not count as left out.
  fn check_ray_reconstructor(&self) {
    let reconstructor: DlssRayReconstructor = self
      .get_dlss()
      .create_ray_reconstructor(DlssRaySettings {
        output: SIZE,
        quality: DlssQuality::Native,
        preset: DlssRayPreset::Default,
      })
      .expect("a reconstructor");
    let color: wgpu::TextureView = self.create_input(TextureFormat::Rgba16Float);
    let depth: wgpu::TextureView = self.create_input(TextureFormat::Depth32Float);
    let motion: wgpu::TextureView = self.create_input(TextureFormat::Rg16Float);
    let diffuse_albedo: wgpu::TextureView = self.create_input(TextureFormat::Rgba16Float);
    let specular_albedo: wgpu::TextureView = self.create_input(TextureFormat::Rgba8Unorm);
    let normals: wgpu::TextureView = self.create_input(TextureFormat::Rgba16Float);
    let hit_distance: wgpu::TextureView = self.create_input(TextureFormat::R16Float);
    let missing: wgpu::TextureView = self.create_input(TextureFormat::R16Float);
    let output: wgpu::TextureView = self.create_output();
    let reconstruct = |diffuse_hit_distance: Option<&wgpu::TextureView>| {
      self.submit(|encoder| {
        reconstructor.record(
          encoder,
          &DlssRayInputs {
            color: &color,
            depth: &depth,
            motion: &motion,
            motion_scale: [1.0; 2],
            diffuse_albedo: &diffuse_albedo,
            specular_albedo: &specular_albedo,
            normals: &normals,
            specular_hit_distance: &hit_distance,
            diffuse_hit_distance,
            transparency: None,
            world_to_view: Mat4::IDENTITY,
            view_to_clip: Mat4::IDENTITY,
            jitter: [0.0; 2],
            render: SIZE,
            output: &output,
            is_reset: true,
            frame_time: Duration::from_millis(16),
            pre_exposure: 1.0,
          },
        )
      })
    };

    missing.texture().destroy();

    assert!(reconstruct(None), "a whole frame");
    assert!(!reconstruct(Some(&missing)), "a missing hit distance");
    assert!(reconstruct(None), "the next whole frame");
  }
}

// A texture the GPU had no memory for has no resource, like a destroyed one. Passing it to NGX would crash the driver,
// and a panic ends a release build. One test covers both backends, because NGX refuses features while it starts on
// another device.
#[test]
fn draws_no_frame_missing_a_texture() {
  for backend in [Backend::Dx12, Backend::Vulkan] {
    let Some(started) = DlssDevice::start(backend) else {
      continue;
    };

    started.check_upscaler();

    if started.get_dlss().has_ray_reconstruction() {
      started.check_ray_reconstructor();
    }
  }
}
