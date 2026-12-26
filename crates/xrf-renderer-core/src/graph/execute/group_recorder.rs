use std::time::{Duration, Instant};

use xrf_collections::VecDeque;

use crate::device::GpuErrorScopes;
use crate::graph::compile::{CompiledPass, EncodeGroup};
use crate::graph::execute::compute_context::ComputeContext;
use crate::graph::execute::encoder_context::EncoderContext;
use crate::graph::execute::executed_group::ExecutedGroup;
use crate::graph::execute::graph_pass_scope::GraphPassScope;
use crate::graph::execute::graph_resources::GraphResources;
use crate::graph::execute::raster_context::RasterContext;
use crate::graph::execute::recorded_group::RecordedGroup;
use crate::graph::graph_owner::GraphOwner;
use crate::graph::record::GraphPassWork;
use crate::graph::timing::{GroupStamps, PassStamps, TimedPass};
use crate::param::BindGroupCache;

/// Recorder of a compiled graph's encode groups, each on the calling thread.
pub(crate) struct GroupRecorder<'r> {
  pub device: &'r wgpu::Device,
  pub cache: &'r BindGroupCache,
  pub resources: &'r GraphResources<'r>,
}

impl GroupRecorder<'_> {
  /// Records one encode group into its own encoder, merging passes that share a render pass.
  ///
  /// When a pass hands over commands, the encoder is finished there, the commands follow it, and a new encoder takes
  /// the later passes. `timing` stamps each pass into the group's own range; the last group also resolves the frame's
  /// stamps. A wgpu error is caught on this thread and returned with the group.
  pub(crate) fn record(
    &self,
    group: &EncodeGroup,
    passes: Vec<CompiledPass<'_>>,
    mut timing: Option<&mut GroupStamps>,
  ) -> RecordedGroup {
    xrf_profiler::scope!("encode group", group.name);

    let recording: Instant = Instant::now();
    let scopes: GpuErrorScopes = GpuErrorScopes::push(self.device);
    let begin = || {
      self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some(group.name),
      })
    };
    let mut encoder: wgpu::CommandEncoder = begin();
    let mut commands: Vec<wgpu::CommandBuffer> = Vec::new();
    let mut finished: Duration = Duration::ZERO;
    let mut pending: VecDeque<CompiledPass<'_>> = passes.into();

    if let Some(stamps) = timing.as_mut() {
      stamps.begin(&mut encoder);
    }

    while let Some(pass) = pending.pop_front() {
      let owner: GraphOwner = pass.pass.owner;
      let timed: TimedPass = match pass.render_pass {
        Some(render_pass) => {
          let mut run: Vec<CompiledPass<'_>> = vec![pass];

          while pending
            .front()
            .is_some_and(|next| next.render_pass == Some(render_pass))
          {
            run.extend(pending.pop_front());
          }

          let timed: TimedPass = TimedPass {
            owner,
            passes: run.iter().map(|pass| pass.pass.name).collect(),
          };

          xrf_profiler::scope!("record", &timed.to_name());

          let stamps: Option<PassStamps> = timing.as_mut().and_then(|timing| timing.begin_pass(&timed));

          self.record_render_pass(&mut encoder, run, stamps.as_ref());

          timed
        }
        None => {
          let timed: TimedPass = TimedPass {
            owner,
            passes: vec![pass.pass.name],
          };

          xrf_profiler::scope!("record", pass.pass.name);

          // Only a pass the graph opens itself can stamp its own ends.
          let stamps: Option<PassStamps> = match &pass.pass.work {
            GraphPassWork::Compute { .. } => timing.as_mut().and_then(|timing| timing.begin_pass(&timed)),
            _ => None,
          };
          let handed: Vec<wgpu::CommandBuffer> = self.record_pass(&mut encoder, pass, stamps.as_ref());

          if !handed.is_empty() {
            let finishing: Instant = Instant::now();

            commands.push(std::mem::replace(&mut encoder, begin()).finish());
            finished += finishing.elapsed();
            commands.extend(handed);
          }

          timed
        }
      };

      if let Some(stamps) = timing.as_mut() {
        stamps.end_pass(&mut encoder, timed);
      }
    }

    if let Some(stamps) = &timing {
      stamps.finish(&mut encoder);
    }

    let finishing: Instant = Instant::now();

    {
      xrf_profiler::scope!("finish", group.name);

      commands.push(encoder.finish());
    }

    // Encoders finished at a hand-over fall inside the recording span, but count as finishing.
    let record: Duration = finishing.duration_since(recording).saturating_sub(finished);

    finished += finishing.elapsed();

    RecordedGroup {
      commands,
      executed: ExecutedGroup {
        name: group.name,
        record,
        finish: finished,
      },
      error: scopes.pop(),
    }
  }

  /// Opens one render pass on the attachments of the run's first pass and records every pass of the run into it.
  fn record_render_pass(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    run: Vec<CompiledPass<'_>>,
    stamps: Option<&PassStamps>,
  ) {
    let first: &GraphPassWork<'_> = &run[0].pass.work;
    let color_attachments: Vec<Option<wgpu::RenderPassColorAttachment<'_>>> = first
      .get_colors()
      .iter()
      .map(|color| {
        Some(wgpu::RenderPassColorAttachment {
          view: self.resources.get_attachment(color.target),
          depth_slice: None,
          resolve_target: None,
          ops: wgpu::Operations {
            load: color.load,
            store: wgpu::StoreOp::Store,
          },
        })
      })
      .collect();
    let depth_stencil_attachment = first.get_depth().map(|depth| wgpu::RenderPassDepthStencilAttachment {
      view: self.resources.get_attachment(depth.target),
      depth_ops: (!depth.is_read_only).then_some(wgpu::Operations {
        load: depth.load,
        store: wgpu::StoreOp::Store,
      }),
      stencil_ops: None,
    });
    let mut render_pass: wgpu::RenderPass<'static> = encoder
      .begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(run[0].pass.name),
        color_attachments: &color_attachments,
        depth_stencil_attachment,
        timestamp_writes: stamps.map(PassStamps::to_render),
        ..Default::default()
      })
      .forget_lifetime();

    for CompiledPass {
      pass,
      textures,
      buffers,
      ..
    } in run
    {
      if let GraphPassWork::Raster { record, .. } = pass.work {
        record(&mut RasterContext {
          pass: &mut render_pass,
          scope: GraphPassScope {
            name: pass.name,
            device: self.device,
            cache: self.cache,
            resources: self.resources,
            textures: &textures,
            buffers: &buffers,
          },
        });
      }
    }
  }

  /// Records a compute or encoder pass and returns the command buffers it handed over, which follow its own.
  fn record_pass(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    CompiledPass {
      pass,
      textures,
      buffers,
      ..
    }: CompiledPass<'_>,
    stamps: Option<&PassStamps>,
  ) -> Vec<wgpu::CommandBuffer> {
    let scope: GraphPassScope<'_> = GraphPassScope {
      name: pass.name,
      device: self.device,
      cache: self.cache,
      resources: self.resources,
      textures: &textures,
      buffers: &buffers,
    };

    match pass.work {
      GraphPassWork::Compute { record } => {
        let mut compute_pass: wgpu::ComputePass<'static> = encoder
          .begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some(pass.name),
            timestamp_writes: stamps.map(PassStamps::to_compute),
          })
          .forget_lifetime();

        record(&mut ComputeContext {
          pass: &mut compute_pass,
          scope,
        });

        Vec::new()
      }
      GraphPassWork::Encoder { record, .. } => {
        let mut context: EncoderContext<'_> = EncoderContext {
          encoder,
          scope,
          handed: Vec::new(),
        };

        record(&mut context);

        context.handed
      }
      GraphPassWork::Raster { .. } => unreachable!("a raster pass always has a render pass"),
    }
  }
}
