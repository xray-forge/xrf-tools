use xrf_error::XrfResult;
use xrf_renderer_core::wgpu;

use crate::ai::cover::ai_node_covers::AiNodeCovers;
use crate::ai::cover::trace::gpu::ai_cover_gpu_batch::AiCoverGpuBatch;
use crate::ai::cover::trace::gpu::ai_cover_gpu_buffers::AiCoverGpuBuffers;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;
use crate::ray::ray_rules::RayRules;

/// Traces batches of the corner nodes' rays by [`RayRules::COVERS`] through a [`RayGpuScene`] (`cover_rays.wgsl`).
pub(crate) struct AiCoverGpuTracer {
  pub(crate) scene: RayGpuScene,
  layout: wgpu::BindGroupLayout,
  pipeline: wgpu::ComputePipeline,
}

impl AiCoverGpuTracer {
  /// The tracer through `scene`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the shader or the pipeline.
  pub(crate) fn new(scene: RayGpuScene) -> XrfResult<Self> {
    let read: wgpu::BufferBindingType = wgpu::BufferBindingType::Storage { read_only: true };
    let layout: wgpu::BindGroupLayout = scene.create_layout(
      "cover rays",
      &[read, read, wgpu::BufferBindingType::Storage { read_only: false }],
    );
    let [pipeline] = scene.create_pipelines(
      "cover rays",
      include_str!("cover_rays.wgsl"),
      &layout,
      ["cs_covers"],
      &[
        ("ROW", RayGpuScene::MOST_WORKGROUPS as f64),
        ("RULES", f64::from(RayRules::COVERS.get_bits())),
      ],
    )?;

    Ok(Self {
      scene,
      layout,
      pipeline,
    })
  }

  /// The covers of each of `batch`'s nodes, through the buffers it keeps, made again larger where it outgrows them.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the dispatch, or its answers cannot be read back.
  pub(crate) fn trace(&self, batch: &mut AiCoverGpuBatch) -> XrfResult<Vec<AiNodeCovers>> {
    if batch.targets.is_empty() {
      return Ok(batch.sum(&[]));
    }

    let held: AiCoverGpuBuffers = batch
      .buffers
      .take()
      .filter(|held| held.is_holding(batch.groups.len(), batch.targets.len()))
      .unwrap_or_else(|| AiCoverGpuBuffers::new(&self.scene, &self.layout, batch.groups.len(), batch.targets.len()));

    {
      xrf_profiler::scope!("cover batch upload");

      let queue: &wgpu::Queue = &self.scene.queue;

      queue.write_buffer(&held.groups, 0, bytemuck::cast_slice(&batch.groups));
      queue.write_buffer(&held.targets, 0, bytemuck::cast_slice(&batch.targets));
    }

    let covers: Vec<AiNodeCovers> = self.scene.dispatch(
      "cover rays",
      &held.transmittances,
      &held.readback,
      (batch.get_ray_count() * size_of::<f32>()) as u64,
      |pass| {
        let row: usize = batch.groups.len().min(RayGpuScene::MOST_WORKGROUPS);

        pass.set_bind_group(1, &held.bind_group, &[]);
        pass.set_pipeline(&self.pipeline);
        pass.dispatch_workgroups(row as u32, batch.groups.len().div_ceil(row) as u32, 1);
      },
      |answers| batch.sum(bytemuck::cast_slice(answers)),
    )?;

    batch.buffers = Some(held);

    Ok(covers)
  }
}
