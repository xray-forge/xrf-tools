use std::sync::Mutex;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::wgpu;

use crate::ray::gpu::ray_gpu_batch::RayGpuBatch;
use crate::ray::gpu::ray_gpu_batch_size::RayGpuBatchSize;
use crate::ray::gpu::ray_gpu_packet::RayGpuPacket;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;
use crate::ray::gpu::ray_gpu_single::RayGpuSingle;
use crate::ray::ray_rules::RayRules;

/// Traces batches of shadow rays through a [`RayGpuScene`] (`shadow_rays.wgsl`), for the detail lighter: each
/// answered with how much light it lets through, as the CPU answers by the batch's [`RayRules`].
pub(crate) struct RayGpuTracer {
  pub(crate) scene: RayGpuScene,
  layout: wgpu::BindGroupLayout,
  packets_pipeline: wgpu::ComputePipeline,
  singles_pipeline: wgpu::ComputePipeline,
  /// The batch's [`RayGpuBatchSize`].
  size: wgpu::Buffer,
  /// The batch's buffers and the bind group over them, made again larger when a batch outgrows them.
  batch: Mutex<Option<RayGpuBatchBuffers>>,
}

/// A batch's buffers, each holding `capacity` of its records, and the bind group over them.
struct RayGpuBatchBuffers {
  /// Packets, origins, singles and rays each holds.
  capacity: [usize; 4],
  packets: wgpu::Buffer,
  origins: wgpu::Buffer,
  singles: wgpu::Buffer,
  transmittances: wgpu::Buffer,
  readback: wgpu::Buffer,
  bind_group: wgpu::BindGroup,
}

impl RayGpuTracer {
  /// Lanes a single rays' workgroup runs, `SINGLE_LANES` in the shader; a packet takes a workgroup of its own.
  const SINGLE_LANES: u32 = 64;

  /// The most single rays one batch holds.
  pub(crate) const MOST_SINGLES: usize = RayGpuScene::MOST_WORKGROUPS * Self::SINGLE_LANES as usize;

  /// The tracer through `scene`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the shader or the pipelines.
  pub(crate) fn new(scene: RayGpuScene) -> XrfResult<Self> {
    let read: wgpu::BufferBindingType = wgpu::BufferBindingType::Storage { read_only: true };
    // One layout both entries share, as each alone names only the bindings it reads.
    let layout: wgpu::BindGroupLayout = scene.create_layout(
      "shadow rays",
      &[
        read,
        read,
        read,
        wgpu::BufferBindingType::Storage { read_only: false },
        wgpu::BufferBindingType::Uniform,
      ],
    );
    let [packets_pipeline, singles_pipeline] = scene.create_pipelines(
      "shadow rays",
      include_str!("shadow_rays.wgsl"),
      &layout,
      ["cs_packets", "cs_singles"],
      &[],
    )?;
    let size: wgpu::Buffer = scene.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("ray batch size"),
      size: size_of::<RayGpuBatchSize>() as u64,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });

    Ok(Self {
      scene,
      layout,
      packets_pipeline,
      singles_pipeline,
      size,
      batch: Mutex::new(None),
    })
  }

  /// How much light each of `batch`'s rays lets through, by its number, by `rules`.
  ///
  /// # Errors
  ///
  /// Returns an error when the batch holds more packets or single rays than one dispatch takes, the GPU refuses its
  /// dispatches, or its answers cannot be read back.
  pub(crate) fn trace(&self, batch: &RayGpuBatch, rules: RayRules) -> XrfResult<Vec<f32>> {
    let packets: usize = batch.packets.len();
    let singles: usize = batch.singles.len();

    if packets > RayGpuScene::MOST_WORKGROUPS || singles > Self::MOST_SINGLES {
      return Err(XrfError::invalid(format!(
        "A ray batch of {packets} packets and {singles} single rays is more than one dispatch takes"
      )));
    }

    if batch.ray_count == 0 {
      return Ok(Vec::new());
    }

    let mut buffers = self
      .batch
      .lock()
      .map_err(|_| XrfError::internal("A ray batch failed while holding the GPU's buffers"))?;
    let wanted: [usize; 4] = [packets, batch.origins.len(), singles, batch.ray_count];

    if buffers
      .as_ref()
      .is_some_and(|held| held.capacity.iter().zip(wanted).any(|(held, wanted)| *held < wanted))
    {
      *buffers = None;
    }

    let held: &RayGpuBatchBuffers = buffers.get_or_insert_with(|| self.create_batch_buffers(wanted));
    {
      xrf_profiler::scope!("ray batch upload");

      let queue: &wgpu::Queue = &self.scene.queue;

      queue.write_buffer(&held.packets, 0, bytemuck::cast_slice(&batch.packets));
      queue.write_buffer(&held.origins, 0, bytemuck::cast_slice(&batch.origins));
      queue.write_buffer(&held.singles, 0, bytemuck::cast_slice(&batch.singles));
      queue.write_buffer(
        &self.size,
        0,
        bytemuck::bytes_of(&RayGpuBatchSize::new(packets as u32, singles as u32, rules.get_bits())),
      );
    }

    self.scene.dispatch(
      "shadow rays",
      &held.transmittances,
      &held.readback,
      (batch.ray_count * size_of::<f32>()) as u64,
      |pass| {
        pass.set_bind_group(1, &held.bind_group, &[]);

        if packets > 0 {
          pass.set_pipeline(&self.packets_pipeline);
          pass.dispatch_workgroups(packets as u32, 1, 1);
        }

        if singles > 0 {
          pass.set_pipeline(&self.singles_pipeline);
          pass.dispatch_workgroups((singles as u32).div_ceil(Self::SINGLE_LANES), 1, 1);
        }
      },
      |answers| bytemuck::cast_slice(answers).to_vec(),
    )
  }

  /// Buffers holding `wanted` packets, origins, single rays and rays, with room to grow by half, and their bind group.
  fn create_batch_buffers(&self, wanted: [usize; 4]) -> RayGpuBatchBuffers {
    let capacity: [usize; 4] = wanted.map(|count| (count + count / 2).max(1));
    let buffer = |label: &str, size: usize, usage: wgpu::BufferUsages| -> wgpu::Buffer {
      self.scene.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size as u64,
        usage,
        mapped_at_creation: false,
      })
    };
    let input = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
    let packets: wgpu::Buffer = buffer("ray packets", capacity[0] * size_of::<RayGpuPacket>(), input);
    let origins: wgpu::Buffer = buffer("ray origins", capacity[1] * size_of::<[f32; 4]>(), input);
    let singles: wgpu::Buffer = buffer("ray singles", capacity[2] * size_of::<RayGpuSingle>(), input);
    let transmittances: wgpu::Buffer = buffer(
      "ray transmittances",
      capacity[3] * size_of::<f32>(),
      wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    );
    let readback: wgpu::Buffer = buffer(
      "ray transmittances read back",
      capacity[3] * size_of::<f32>(),
      wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
    );
    let bind_group: wgpu::BindGroup = self.scene.create_bind_group(
      "shadow rays",
      &self.layout,
      &[&packets, &origins, &singles, &transmittances, &self.size],
    );

    RayGpuBatchBuffers {
      capacity,
      packets,
      origins,
      singles,
      transmittances,
      readback,
      bind_group,
    }
  }
}
