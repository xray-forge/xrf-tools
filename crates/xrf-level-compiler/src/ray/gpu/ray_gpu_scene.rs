use std::fmt::Display;
use std::sync::mpsc;

use xrf_error::{XrfError, XrfResult};
use xrf_geometry::{BvhTracer, Tracer};
use xrf_renderer_core::{BufferInit, GpuErrorScopes, RayQueryDevice, wgpu};

use crate::ray::gpu::ray_gpu_alpha_face::RayGpuAlphaFace;
use crate::ray::gpu::ray_gpu_alpha_texture::RayGpuAlphaTexture;
use crate::ray::gpu::ray_gpu_alpha_textures::RayGpuAlphaTextures;
use crate::shadow::shadow_face::ShadowFace;
use crate::shadow::shadow_materials::ShadowMaterials;

/// Ray model on a GPU, traced with ray queries through `ray_scene.wgsl`.
///
/// It holds one acceleration structure of an opaque and an alpha geometry with the alpha textures, uploaded once, and
/// creates the pipelines, bindings and dispatches of every shader that traces it.
pub(crate) struct RayGpuScene {
  pub(crate) device: wgpu::Device,
  pub(crate) queue: wgpu::Queue,
  /// GPU name for reports.
  name: String,
  layout: wgpu::BindGroupLayout,
  bind_group: wgpu::BindGroup,
  /// Skip code of each ray model face: its geometry in the top bit and its index in that geometry.
  ///
  /// A face that passes light is not in the structure and has [`Self::NO_SKIP`].
  skips: Vec<u32>,
  /// Kept alive for the top level that references it.
  _blas: wgpu::Blas,
}

/// Corners of the opaque and the alpha faces, and each ray model face's skip code.
struct RaySplitFaces {
  opaque: Vec<[f32; 3]>,
  alpha: Vec<[f32; 3]>,
  skips: Vec<u32>,
}

impl RayGpuScene {
  /// Skip code that matches no face.
  pub(crate) const NO_SKIP: u32 = u32::MAX;

  /// Most workgroups along one side of a dispatch.
  pub(crate) const MOST_WORKGROUPS: usize = 65_535;

  /// Bit of a skip code that marks the alpha geometry.
  const ALPHA_GEOMETRY: u32 = 1 << 31;

  /// Identity transform of the ray model, 3 by 4 row-major.
  const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];

  /// Uploads the faces of `tracer` and the alpha textures of `shadows` to `device`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a buffer or the structure, is out of memory or is lost.
  pub(crate) fn new(device: &RayQueryDevice, tracer: &BvhTracer, shadows: &ShadowMaterials) -> XrfResult<Self> {
    let RayQueryDevice {
      device: gpu,
      queue,
      name,
    } = device.clone();
    let scopes: GpuErrorScopes = GpuErrorScopes::push(&gpu);
    let RaySplitFaces {
      opaque,
      alpha: alpha_corners,
      skips,
    } = Self::split_faces(tracer, shadows)?;
    let storage = |label: &str, bytes: &[u8], usage: wgpu::BufferUsages| -> XrfResult<wgpu::Buffer> {
      // A binding cannot be empty, so an empty array is bound as one element of the widest record.
      let padded: Vec<u8> = if bytes.is_empty() {
        vec![0; size_of::<RayGpuAlphaFace>()]
      } else {
        bytes.to_vec()
      };

      BufferInit::try_create(
        &gpu,
        &wgpu::util::BufferInitDescriptor {
          label: Some(label),
          contents: &padded,
          usage: wgpu::BufferUsages::STORAGE | usage,
        },
      )
    };
    let model = |corners: &[[f32; 3]]| -> XrfResult<wgpu::Buffer> {
      storage(
        "ray model",
        bytemuck::cast_slice(corners),
        wgpu::BufferUsages::BLAS_INPUT,
      )
    };
    let geometries: [(wgpu::Buffer, wgpu::BlasTriangleGeometrySizeDescriptor); 2] = [
      (
        model(&opaque)?,
        &opaque,
        wgpu::AccelerationStructureGeometryFlags::OPAQUE,
      ),
      // Each alpha face must be tested once a ray, or its transmittance would count twice.
      (
        model(&alpha_corners)?,
        &alpha_corners,
        wgpu::AccelerationStructureGeometryFlags::NO_DUPLICATE_ANY_HIT_INVOCATION,
      ),
    ]
    .map(|(buffer, corners, flags)| {
      (
        buffer,
        wgpu::BlasTriangleGeometrySizeDescriptor {
          vertex_format: wgpu::VertexFormat::Float32x3,
          vertex_count: corners.len() as u32,
          index_format: None,
          index_count: None,
          flags,
        },
      )
    });
    let alpha_faces: Vec<RayGpuAlphaFace> = shadows.get_alpha_faces().map(RayGpuAlphaFace::of).collect();
    let RayGpuAlphaTextures {
      records: alpha_textures,
      bytes: alpha,
    } = RayGpuAlphaTexture::pack(shadows.get_textures());
    let blas: wgpu::Blas = gpu.create_blas(
      &wgpu::CreateBlasDescriptor {
        label: Some("ray model"),
        flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE,
        update_mode: wgpu::AccelerationStructureUpdateMode::Build,
      },
      wgpu::BlasGeometrySizeDescriptors::Triangles {
        descriptors: geometries.iter().map(|(_, size)| size.clone()).collect(),
      },
    );
    let mut tlas: wgpu::Tlas = gpu.create_tlas(&wgpu::CreateTlasDescriptor {
      label: Some("ray model"),
      max_instances: 1,
      flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE,
      update_mode: wgpu::AccelerationStructureUpdateMode::Build,
    });

    tlas[0] = Some(wgpu::TlasInstance::new(
      &blas,
      Self::IDENTITY,
      0,
      0xff,
      0,
      wgpu::AccelerationStructureInstanceFlags::empty(),
    ));

    let mut encoder: wgpu::CommandEncoder = gpu.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("ray model build"),
    });

    encoder.build_acceleration_structures(
      std::iter::once(&wgpu::BlasBuildEntry {
        blas: &blas,
        update_mode: wgpu::AccelerationStructureUpdateMode::Build,
        geometry: wgpu::BlasGeometries::TriangleGeometries(
          geometries
            .iter()
            .map(|(vertices, size)| wgpu::BlasTriangleGeometry {
              size,
              vertex_buffer: vertices,
              first_vertex: 0,
              vertex_stride: 12,
              index_buffer: None,
              first_index: None,
              transform_buffer: None,
              transform_buffer_offset: None,
            })
            .collect(),
        ),
      }),
      std::iter::once(&tlas),
    );
    queue.submit(std::iter::once(encoder.finish()));

    let buffers: [wgpu::Buffer; 3] = [
      storage(
        "ray alpha faces",
        bytemuck::cast_slice(&alpha_faces),
        wgpu::BufferUsages::empty(),
      )?,
      storage(
        "ray alpha textures",
        bytemuck::cast_slice(&alpha_textures),
        wgpu::BufferUsages::empty(),
      )?,
      storage("ray alpha", &alpha, wgpu::BufferUsages::empty())?,
    ];
    let mut layout: Vec<wgpu::BindGroupLayoutEntry> = vec![wgpu::BindGroupLayoutEntry {
      binding: 0,
      visibility: wgpu::ShaderStages::COMPUTE,
      ty: wgpu::BindingType::AccelerationStructure { vertex_return: false },
      count: None,
    }];
    let mut entries: Vec<wgpu::BindGroupEntry<'_>> = vec![wgpu::BindGroupEntry {
      binding: 0,
      resource: wgpu::BindingResource::AccelerationStructure(&tlas),
    }];

    // The shader reads the corners for the CPU's face test (`RULE_CPU_TEST`).
    for (buffer, binding) in buffers
      .iter()
      .chain(geometries.iter().map(|(corners, _)| corners))
      .zip(1..)
    {
      layout.push(Self::layout_entry(
        binding,
        wgpu::BufferBindingType::Storage { read_only: true },
      ));
      entries.push(wgpu::BindGroupEntry {
        binding,
        resource: buffer.as_entire_binding(),
      });
    }

    let layout: wgpu::BindGroupLayout = gpu.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("ray scene"),
      entries: &layout,
    });
    let bind_group: wgpu::BindGroup = gpu.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("ray scene"),
      layout: &layout,
      entries: &entries,
    });

    if let Some(error) = scopes.pop() {
      return Err(XrfError::invalid(format!(
        "The GPU '{name}' refused the ray model: {error}"
      )));
    }

    Ok(Self {
      device: gpu,
      queue,
      name,
      layout,
      bind_group,
      skips,
      _blas: blas,
    })
  }

  /// Returns the skip code of a ray model face, or [`Self::NO_SKIP`] for `None` or a face not in the structure.
  pub(crate) fn get_skip(&self, face: Option<u32>) -> u32 {
    face
      .and_then(|face| self.skips.get(face as usize).copied())
      .unwrap_or(Self::NO_SKIP)
  }

  /// Creates the layout of a shader's own buffers, bind group 1, with bindings in the order of `types`.
  pub(crate) fn create_layout(&self, label: &str, types: &[wgpu::BufferBindingType]) -> wgpu::BindGroupLayout {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = types
      .iter()
      .zip(0..)
      .map(|(ty, binding)| Self::layout_entry(binding, *ty))
      .collect();

    self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some(label),
      entries: &entries,
    })
  }

  /// Creates the bind group of `buffers` for a layout from [`Self::create_layout`], in binding order.
  pub(crate) fn create_bind_group(
    &self,
    label: &str,
    layout: &wgpu::BindGroupLayout,
    buffers: &[&wgpu::Buffer],
  ) -> wgpu::BindGroup {
    let entries: Vec<wgpu::BindGroupEntry<'_>> = buffers
      .iter()
      .zip(0..)
      .map(|(buffer, binding)| wgpu::BindGroupEntry {
        binding,
        resource: buffer.as_entire_binding(),
      })
      .collect();

    self.device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some(label),
      layout,
      entries: &entries,
    })
  }

  /// Creates a compute pipeline for each of `entries` in `source`, compiled after `ray_scene.wgsl`.
  ///
  /// `layout` describes the shader's own buffers, and `constants` set its overrides.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the shader or a pipeline.
  pub(crate) fn create_pipelines<const COUNT: usize>(
    &self,
    label: &str,
    source: &str,
    layout: &wgpu::BindGroupLayout,
    entries: [&str; COUNT],
    constants: &[(&str, f64)],
  ) -> XrfResult<[wgpu::ComputePipeline; COUNT]> {
    let scopes: GpuErrorScopes = GpuErrorScopes::push(&self.device);
    let module: wgpu::ShaderModule = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some(label),
      source: wgpu::ShaderSource::Wgsl(format!("{}\n{source}", include_str!("ray_scene.wgsl")).into()),
    });
    let pipeline_layout: wgpu::PipelineLayout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some(label),
      bind_group_layouts: &[Some(&self.layout), Some(layout)],
      immediate_size: 0,
    });
    let pipelines: [wgpu::ComputePipeline; COUNT] = entries.map(|entry| {
      self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: Some(&pipeline_layout),
        module: &module,
        entry_point: Some(entry),
        compilation_options: wgpu::PipelineCompilationOptions {
          constants,
          ..Default::default()
        },
        cache: None,
      })
    });

    if let Some(error) = scopes.pop() {
      let messages: Vec<String> = pollster::block_on(module.get_compilation_info())
        .messages
        .iter()
        .map(|message| format!("{:?}: {}", message.location, message.message))
        .collect();

      return Err(XrfError::invalid(format!(
        "The GPU '{}' refused the {label} shader: {error}{}",
        self.name,
        messages.join("; ")
      )));
    }

    Ok(pipelines)
  }

  /// Runs the dispatches `record` adds to one pass with the scene bound, and passes the first `bytes` of `answers` to
  /// `read`.
  ///
  /// `readback` must be at least as large as `bytes`. Threads may dispatch at once, each with its own buffers.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the dispatches, does not finish them, or its results cannot be read back.
  pub(crate) fn dispatch<T>(
    &self,
    label: &str,
    answers: &wgpu::Buffer,
    readback: &wgpu::Buffer,
    bytes: u64,
    record: impl FnOnce(&mut wgpu::ComputePass<'_>),
    read: impl FnOnce(&[u8]) -> T,
  ) -> XrfResult<T> {
    let scopes: GpuErrorScopes = GpuErrorScopes::push(&self.device);
    let mut encoder: wgpu::CommandEncoder = self
      .device
      .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) });

    {
      let mut pass: wgpu::ComputePass<'_> = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some(label),
        timestamp_writes: None,
      });

      pass.set_bind_group(0, &self.bind_group, &[]);
      record(&mut pass);
    }

    encoder.copy_buffer_to_buffer(answers, 0, readback, 0, bytes);

    let slice: wgpu::BufferSlice<'_> = readback.slice(..bytes);

    let unfinished = |error: &dyn Display| XrfError::internal(format!("The GPU did not finish the {label}: {error}"));
    let (answered, mapping) = mpsc::channel();

    {
      xrf_profiler::scope!("ray batch on the GPU", label);

      // `None` for a refused submission, whose error the scope holds.
      let submission: Option<wgpu::SubmissionIndex> = self.queue.submit(std::iter::once(encoder.finish()));

      slice.map_async(wgpu::MapMode::Read, move |result| {
        // The receiver is gone when the wait below failed first.
        let _ = answered.send(result);
      });
      self
        .device
        .poll(wgpu::PollType::Wait {
          submission_index: submission,
          timeout: None,
        })
        .map_err(|error| unfinished(&error))?;
    }

    if let Some(error) = scopes.pop() {
      return Err(XrfError::invalid(format!(
        "The GPU '{}' refused the {label}: {error}",
        self.name
      )));
    }

    // Another thread's wait may have picked up this mapping and still be running its callback.
    mapping
      .recv()
      .map_err(|error| unfinished(&error))?
      .map_err(|error| unfinished(&error))?;

    xrf_profiler::scope!("ray batch read back", label);

    let read: T = read(
      &slice
        .get_mapped_range()
        .map_err(|error| XrfError::internal(format!("The {label} were not read back: {error}")))?,
    );

    readback.unmap();

    Ok(read)
  }

  /// Returns the layout entry of a compute shader's buffer.
  fn layout_entry(binding: u32, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
      binding,
      visibility: wgpu::ShaderStages::COMPUTE,
      ty: wgpu::BindingType::Buffer {
        ty,
        has_dynamic_offset: false,
        min_binding_size: None,
      },
      count: None,
    }
  }

  /// Splits the ray model's faces into opaque and alpha geometry, leaving out those that pass light.
  ///
  /// Alpha faces keep the order of `ShadowMaterials::get_alpha_faces`. A geometry cannot be empty, so an empty one
  /// holds a triangle of NaN corners, which no ray meets.
  fn split_faces(tracer: &BvhTracer, shadows: &ShadowMaterials) -> XrfResult<RaySplitFaces> {
    let parts: &[ShadowFace] = shadows.get_faces();
    let alpha_count: usize = shadows.get_alpha_faces().count();
    let mut opaque: Vec<[f32; 3]> = Vec::new();
    let mut alpha: Vec<[f32; 3]> = vec![[f32::NAN; 3]; alpha_count.max(1) * 3];
    let mut skips: Vec<u32> = Vec::with_capacity(parts.len());

    for (face, part) in parts.iter().enumerate() {
      let face: u32 = u32::try_from(face)
        .map_err(|_| XrfError::invalid("The ray model holds more faces than a GPU structure takes"))?;
      let corners: [[f32; 3]; 3] = tracer.get_triangle(face).corners.map(|corner| corner.to_array());

      match *part {
        ShadowFace::None => skips.push(Self::NO_SKIP),
        ShadowFace::Opaque => {
          skips.push((opaque.len() / 3) as u32);
          opaque.extend(corners);
        }
        ShadowFace::AlphaTested(index) => {
          let start: usize = index as usize * 3;

          skips.push(Self::ALPHA_GEOMETRY | index);
          alpha[start..start + 3].copy_from_slice(&corners);
        }
      }
    }

    if opaque.is_empty() {
      opaque = vec![[f32::NAN; 3]; 3];
    }

    Ok(RaySplitFaces { opaque, alpha, skips })
  }
}
