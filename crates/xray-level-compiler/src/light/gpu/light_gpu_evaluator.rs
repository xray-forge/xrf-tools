use std::sync::{Mutex, MutexGuard};

use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_renderer_core::{BufferInit, wgpu};

use crate::light::gpu::light_gpu_batch::LightGpuBatch;
use crate::light::gpu::light_gpu_cluster::LightGpuCluster;
use crate::light::gpu::light_gpu_color::LightGpuColor;
use crate::light::gpu::light_gpu_point::LightGpuPoint;
use crate::light::gpu::light_gpu_source::LightGpuSource;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_point::LightPoint;
use crate::light::source::light_sources::LightSources;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;

/// Evaluates [`LightPoint::LEVEL`] for batches of points on the GPU, through a [`RayGpuScene`] (`light_points.wgsl`).
pub(crate) struct LightGpuEvaluator {
  pub(crate) scene: RayGpuScene,
  layout: wgpu::BindGroupLayout,
  pipeline: wgpu::ComputePipeline,
  /// Lights of every role in turn.
  lights: wgpu::Buffer,
  /// Buffers not in use, at most as many as batches were lit at once; one is replaced when a batch outgrows it.
  idle: Mutex<Vec<LightGpuBatchBuffers>>,
}

/// GPU buffers of a batch and their bind group.
struct LightGpuBatchBuffers {
  /// Number of points, clusters and clusters' lights the buffers can hold.
  capacity: [usize; 3],
  points: wgpu::Buffer,
  clusters: wgpu::Buffer,
  cluster_lights: wgpu::Buffer,
  colors: wgpu::Buffer,
  readback: wgpu::Buffer,
  bind_group: wgpu::BindGroup,
}

impl LightGpuEvaluator {
  /// Creates an evaluator of `lights` over `scene`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the shader or the pipeline, cannot create the lights' buffer or is lost.
  pub(crate) fn new(scene: RayGpuScene, lights: &LightSources) -> XrfResult<Self> {
    let read: wgpu::BufferBindingType = wgpu::BufferBindingType::Storage { read_only: true };
    let layout: wgpu::BindGroupLayout = scene.create_layout(
      "light points",
      &[
        read,
        read,
        read,
        read,
        wgpu::BufferBindingType::Storage { read_only: false },
      ],
    );
    let [pipeline] = scene.create_pipelines(
      "light points",
      include_str!("light_points.wgsl"),
      &layout,
      ["cs_light"],
      &[
        ("POINT_LIFT", f64::from(LightPoint::POINT_LIFT)),
        ("HEMI_LIFT", f64::from(LightPoint::HEMI_LIFT)),
        ("DIRECTIONAL_RANGE", f64::from(LightPoint::DIRECTIONAL_RANGE)),
        ("RULES", f64::from(LightPoint::LEVEL.variant.get_rules().get_bits())),
      ],
    )?;
    let mut sources: Vec<LightGpuSource> = lights
      .iter()
      .flat_map(|(_, lights)| lights)
      .map(LightGpuSource::from)
      .collect();

    // A binding cannot be empty; no cluster refers to this light.
    if sources.is_empty() {
      sources.push(bytemuck::Zeroable::zeroed());
    }

    let lights: wgpu::Buffer = BufferInit::try_create(
      &scene.device,
      &wgpu::util::BufferInitDescriptor {
        label: Some("lights"),
        contents: bytemuck::cast_slice(&sources),
        usage: wgpu::BufferUsages::STORAGE,
      },
    )?;

    Ok(Self {
      scene,
      layout,
      pipeline,
      lights,
      idle: Mutex::new(Vec::new()),
    })
  }

  /// Appends the light of each of `points`, those of `batch`, to `colors` in order.
  ///
  /// Threads may evaluate batches at once; the GPU runs them in turn.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the dispatch, or its results cannot be read back.
  pub(crate) fn evaluate(
    &self,
    batch: &LightGpuBatch,
    points: &[LightGpuPoint],
    colors: &mut Vec<LightColor>,
  ) -> XrfResult {
    if points.is_empty() {
      return Ok(());
    }

    let wanted: [usize; 3] = [points.len(), batch.clusters.len(), batch.cluster_lights.len()];
    let held: LightGpuBatchBuffers = self
      .lock_idle()?
      .pop()
      .filter(|held| held.capacity.iter().zip(wanted).all(|(held, wanted)| *held >= wanted))
      .unwrap_or_else(|| self.create_batch_buffers(wanted));

    {
      xrf_profiler::scope!("light batch upload");

      let queue: &wgpu::Queue = &self.scene.queue;

      queue.write_buffer(&held.points, 0, bytemuck::cast_slice(points));
      queue.write_buffer(&held.clusters, 0, bytemuck::cast_slice(&batch.clusters));
      queue.write_buffer(&held.cluster_lights, 0, bytemuck::cast_slice(&batch.cluster_lights));
    }

    self.scene.dispatch(
      "light points",
      &held.colors,
      &held.readback,
      (points.len() * size_of::<LightGpuColor>()) as u64,
      |pass| {
        pass.set_bind_group(1, &held.bind_group, &[]);
        pass.set_pipeline(&self.pipeline);
        pass.dispatch_workgroups(batch.clusters.len() as u32, 1, 1);
      },
      |answers| {
        colors.par_extend(
          bytemuck::cast_slice::<u8, LightGpuColor>(answers)
            .par_iter()
            .map(LightColor::from),
        );
      },
    )?;
    self.lock_idle()?.push(held);

    Ok(())
  }

  /// Locks the idle buffers; hold the lock only to take or return one.
  fn lock_idle(&self) -> XrfResult<MutexGuard<'_, Vec<LightGpuBatchBuffers>>> {
    self
      .idle
      .lock()
      .map_err(|_| XrfError::internal("A light batch failed while holding the GPU's buffers"))
  }

  /// Creates buffers for half again as many points, clusters and clusters' lights as `wanted`, with their bind group.
  fn create_batch_buffers(&self, wanted: [usize; 3]) -> LightGpuBatchBuffers {
    let capacity: [usize; 3] = wanted.map(|count| (count + count / 2).max(1));
    let buffer = |label: &str, size: usize, usage: wgpu::BufferUsages| -> wgpu::Buffer {
      self.scene.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size as u64,
        usage,
        mapped_at_creation: false,
      })
    };
    let input = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
    let points: wgpu::Buffer = buffer("light points", capacity[0] * size_of::<LightGpuPoint>(), input);
    let clusters: wgpu::Buffer = buffer("light clusters", capacity[1] * size_of::<LightGpuCluster>(), input);
    let cluster_lights: wgpu::Buffer = buffer("light clusters' lights", capacity[2] * size_of::<u32>(), input);
    let colors: wgpu::Buffer = buffer(
      "light colors",
      capacity[0] * size_of::<LightGpuColor>(),
      wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    );
    let readback: wgpu::Buffer = buffer(
      "light colors read back",
      capacity[0] * size_of::<LightGpuColor>(),
      wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
    );
    let bind_group: wgpu::BindGroup = self.scene.create_bind_group(
      "light points",
      &self.layout,
      &[&self.lights, &points, &clusters, &cluster_lights, &colors],
    );

    LightGpuBatchBuffers {
      capacity,
      points,
      clusters,
      cluster_lights,
      colors,
      readback,
      bind_group,
    }
  }
}
