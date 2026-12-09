use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::graph::compile::{CompiledPass, EncodeGroup};
use crate::graph::execute::compute_context::ComputeContext;
use crate::graph::execute::encoder_context::EncoderContext;
use crate::graph::execute::executed_group::ExecutedGroup;
use crate::graph::execute::graph_pass_scope::GraphPassScope;
use crate::graph::execute::graph_resources::GraphResources;
use crate::graph::execute::pass_marker::PassMarker;
use crate::graph::execute::raster_context::RasterContext;
use crate::graph::execute::recorded_group::RecordedGroup;
use crate::graph::graph_owner::GraphOwner;
use crate::graph::record::GraphPassWork;
use crate::graph::timing::{GroupStamps, TimedPass};
use crate::param::BindGroupCache;

/// Records a compiled graph's encode groups over the resources resolved for the frame, each group on the thread asking
/// for it.
pub(crate) struct GroupRecorder<'r> {
  pub device: &'r wgpu::Device,
  pub cache: &'r BindGroupCache,
  pub resources: &'r GraphResources<'r>,
}

/// What a pass recorded outside a render pass left for its group to take up.
#[derive(Default)]
struct PassLeftover {
  /// Whether it stamped stages of its own, which time it in place of a stamp ending it.
  is_marked: bool,
  /// Commands it handed over, recorded apart, which follow its own.
  handed: Vec<wgpu::CommandBuffer>,
}

impl GroupRecorder<'_> {
  /// Records one encode group's passes into an encoder of its own, a run of passes sharing a render pass into one, and
  /// finishes it; where a pass hands over commands recorded apart, the encoder is finished there, they follow it, and a
  /// new encoder takes the passes after. `timing` stamps each pass into the group's own range, and resolves the frame's
  /// stamps where the group is the last. What wgpu refused of it, recording or finishing, comes back beside it, caught
  /// on the thread recording it.
  pub(crate) fn record(
    &self,
    group: &EncodeGroup,
    passes: Vec<CompiledPass<'_>>,
    mut timing: Option<&mut GroupStamps>,
  ) -> RecordedGroup {
    xrf_profiler::scope!("encode group", group.name);

    let recording: Instant = Instant::now();
    let out_of_memory: wgpu::ErrorScopeGuard = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let validation: wgpu::ErrorScopeGuard = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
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
      stamps.stamp(&mut encoder, None);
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

          self.record_render_pass(&mut encoder, run);

          timed
        }
        None => {
          let timed: TimedPass = TimedPass {
            owner,
            passes: vec![pass.pass.name],
          };

          xrf_profiler::scope!("record", pass.pass.name);

          let PassLeftover { is_marked, handed } = self.record_pass(&mut encoder, pass, timing.as_deref_mut());

          if !handed.is_empty() {
            let finishing: Instant = Instant::now();

            commands.push(std::mem::replace(&mut encoder, begin()).finish());
            finished += finishing.elapsed();
            commands.extend(handed);
          }

          // A pass that marked its own stages is timed by them.
          if is_marked {
            continue;
          }

          timed
        }
      };

      if let Some(stamps) = timing.as_mut() {
        stamps.stamp(&mut encoder, Some(timed));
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

    // The finishes of encoders a hand-over ended fall inside the recording's span, and count as encoding.
    let record: Duration = finishing.duration_since(recording).saturating_sub(finished);

    finished += finishing.elapsed();

    RecordedGroup {
      commands,
      executed: ExecutedGroup {
        name: group.name,
        record,
        finish: finished,
      },
      error: pollster::block_on(validation.pop()).or(pollster::block_on(out_of_memory.pop())),
    }
  }

  /// Opens one render pass on the run's attachments, as its first pass declares them, and records every pass of the
  /// run into it.
  fn record_render_pass(&self, encoder: &mut wgpu::CommandEncoder, run: Vec<CompiledPass<'_>>) {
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

  /// Records a compute or encoder pass.
  fn record_pass(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    CompiledPass {
      pass,
      textures,
      buffers,
      ..
    }: CompiledPass<'_>,
    timer: Option<&mut GroupStamps>,
  ) -> PassLeftover {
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
            timestamp_writes: None,
          })
          .forget_lifetime();

        record(&mut ComputeContext {
          pass: &mut compute_pass,
          scope,
        });

        PassLeftover::default()
      }
      GraphPassWork::Encoder { record, .. } => {
        let mut context: EncoderContext<'_> = EncoderContext {
          encoder,
          scope,
          marker: PassMarker {
            timer,
            owner: pass.owner,
            is_marked: false,
          },
          handed: Vec::new(),
        };

        record(&mut context);

        PassLeftover {
          is_marked: context.marker.is_marked,
          handed: context.handed,
        }
      }
      GraphPassWork::Raster { .. } => unreachable!("a raster pass always has a render pass"),
    }
  }
}
