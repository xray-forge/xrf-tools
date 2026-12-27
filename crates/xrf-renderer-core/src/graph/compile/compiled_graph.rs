use std::hash::Hash;
use std::time::{Duration, Instant};

use xrf_collections::{HashMap, VecDeque};
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;

use crate::graph::compile::compiled_pass::CompiledPass;
use crate::graph::compile::encode_group::EncodeGroup;
use crate::graph::compile::transient_slot::TransientSlot;
use crate::graph::execute::{
  ExecutedGraph, ExecutedGroup, GraphBindings, GraphResources, GraphRuntime, GroupRecorder, RecordedGroup,
};
use crate::graph::pool::{TransientBufferKey, TransientTextureKey};
use crate::graph::record::{GraphBufferRecord, GraphTextureRecord};
use crate::graph::report::GraphReport;
use crate::graph::resource::{GraphBuffer, GraphTexture};
use crate::graph::timing::GroupStamps;

/// Frame graph ready to execute: the surviving passes in order, their merged render passes, the encode groups, and the
/// pool slot of each transient.
pub struct CompiledGraph<'a> {
  pub(crate) textures: Vec<GraphTextureRecord>,
  pub(crate) buffers: Vec<GraphBufferRecord>,
  pub(crate) passes: Vec<CompiledPass<'a>>,
  pub(crate) culled: Vec<&'static str>,
  pub(crate) groups: Vec<EncodeGroup>,
  pub(crate) texture_slots: Vec<Option<TransientSlot<TransientTextureKey>>>,
  pub(crate) buffer_slots: Vec<Option<TransientSlot<TransientBufferKey>>>,
}

impl CompiledGraph<'_> {
  /// Returns the names of the surviving passes, in running order.
  pub fn list_pass_names(&self) -> Vec<&'static str> {
    self.passes.iter().map(|pass| pass.pass.name).collect()
  }

  /// Returns the names of the culled passes, in declaration order.
  pub fn get_culled(&self) -> &[&'static str] {
    &self.culled
  }

  /// Returns the number of render passes the raster passes merge into.
  pub fn get_render_pass_count(&self) -> usize {
    // Render passes are numbered in order, so the last raster pass has the highest index.
    self
      .passes
      .iter()
      .rev()
      .find_map(|pass| pass.render_pass)
      .map_or(0, |last| last + 1)
  }

  pub fn get_groups(&self) -> &[EncodeGroup] {
    &self.groups
  }

  /// Returns the pool slot of a transient texture, or `None` for an import or a texture no surviving pass uses.
  pub fn get_texture_slot(&self, texture: GraphTexture) -> Option<&TransientSlot<TransientTextureKey>> {
    self.texture_slots[texture.get_index()].as_ref()
  }

  /// Returns the pool slot of a transient buffer, or `None` for an import or a buffer no surviving pass uses.
  pub fn get_buffer_slot(&self, buffer: GraphBuffer) -> Option<&TransientSlot<TransientBufferKey>> {
    self.buffer_slots[buffer.get_index()].as_ref()
  }

  /// Returns a serializable report of the compiled graph.
  pub fn describe(&self) -> GraphReport {
    GraphReport::of(self)
  }

  /// Records the frame and returns its command buffers, in order for one submit, with the CPU cost of each group.
  ///
  /// The runtime's upload ring is flushed first, so uniforms bind from the buffer they are in. Transients come from the
  /// pool, imports from `bindings`, and encode groups record in parallel. When the runtime's timer is on, call
  /// [`GraphTimer::request`](crate::GraphTimer::request) after the submit.
  ///
  /// # Errors
  ///
  /// Returns an error when an import of a surviving pass is unbound, or bound to a resource of another size, format or
  /// mip count or with too little usage, and drops the whole frame when wgpu refuses any group.
  pub fn execute(
    self,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    runtime: &mut GraphRuntime,
    bindings: &GraphBindings<'_>,
  ) -> XrfResult<ExecutedGraph> {
    let GraphRuntime {
      pool,
      bind_groups,
      attachment_views,
      uploads,
      timer,
    } = runtime;

    // Flushing may replace the ring's buffer, so it comes before anything resolves that buffer.
    {
      xrf_profiler::scope!("flush uploads");

      uploads.flush(device, queue);
    }

    {
      xrf_profiler::scope!("reserve resources");

      pool.begin_frame();
      bind_groups.begin_frame();
      attachment_views.begin_frame();

      for (key, count) in Self::count_slots(&self.texture_slots) {
        pool.reserve_textures(device, key, count);
      }

      for (key, count) in Self::count_slots(&self.buffer_slots) {
        pool.reserve_buffers(device, key, count);
      }
    }

    let resources: GraphResources<'_> = {
      xrf_profiler::scope!("resolve resources");

      let mut resources: GraphResources<'_> = GraphResources::resolve(&self, pool, bindings, uploads.get_buffer())?;

      resources.view_attachments(&self, attachment_views);

      resources
    };

    let recorder: GroupRecorder<'_> = GroupRecorder {
      device,
      cache: bind_groups,
      resources: &resources,
    };
    let CompiledGraph { passes, groups, .. } = self;
    let counts: Vec<u32> = groups
      .iter()
      .map(|group| Self::count_timed(&passes[group.passes.clone()]))
      .collect();
    let mut stamps: Vec<Option<GroupStamps>> = match timer.begin_frame(device, &counts) {
      Some(stamps) => stamps.into_iter().map(Some).collect(),
      None => groups.iter().map(|_| None).collect(),
    };
    let mut pending: VecDeque<CompiledPass<'_>> = passes.into();
    let batches: Vec<Vec<CompiledPass<'_>>> = groups
      .iter()
      .map(|group| pending.drain(..group.passes.len()).collect())
      .collect();
    let started: Instant = Instant::now();
    let recorded: Vec<RecordedGroup> = {
      xrf_profiler::scope!("record groups");

      batches
        .into_par_iter()
        .zip(groups.par_iter())
        .zip(stamps.par_iter_mut())
        .map(|((passes, group), stamps)| recorder.record(group, passes, stamps.as_mut()))
        .collect()
    };
    let errors: Vec<String> = recorded.iter().filter_map(RecordedGroup::describe_error).collect();

    // One refused group drops the whole frame, because the others drew parts of an unfinished one. Its stamps are never
    // submitted, so the timer takes none.
    if !errors.is_empty() {
      return Err(XrfError::invalid(format!(
        "The frame was dropped: {}",
        errors.join("; ")
      )));
    }

    let mut commands: Vec<wgpu::CommandBuffer> = Vec::new();
    let mut executed: Vec<ExecutedGroup> = Vec::with_capacity(recorded.len());

    for group in recorded {
      commands.extend(group.commands);
      executed.push(group.executed);
    }

    let encode: Duration = started.elapsed();

    if let Some(stamps) = stamps.into_iter().collect::<Option<Vec<GroupStamps>>>() {
      timer.finish_frame(stamps);
    }

    Ok(ExecutedGraph {
      commands,
      groups: executed,
      encode,
    })
  }

  /// Counts the timed passes of a group, each merged render pass once.
  fn count_timed(passes: &[CompiledPass<'_>]) -> u32 {
    passes
      .iter()
      .enumerate()
      .filter(|(index, pass)| {
        pass.render_pass.is_none() || *index == 0 || passes[*index - 1].render_pass != pass.render_pass
      })
      .count() as u32
  }

  /// Counts the resources of each key the frame needs from the pool.
  fn count_slots<K: Copy + Eq + Hash>(slots: &[Option<TransientSlot<K>>]) -> HashMap<K, usize> {
    let mut counts: HashMap<K, usize> = HashMap::new();

    for slot in slots.iter().flatten() {
      let count: &mut usize = counts.entry(slot.key).or_default();

      *count = (*count).max(slot.ordinal + 1);
    }

    counts
  }
}
