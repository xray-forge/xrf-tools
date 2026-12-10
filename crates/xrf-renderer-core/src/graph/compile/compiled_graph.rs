use std::collections::VecDeque;
use std::hash::Hash;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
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

/// A frame graph ready to execute: its surviving passes in order, the render passes they share, the encode groups they
/// are recorded in, and the slot each transient takes in the pool.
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
  /// The surviving passes' names, in the order they run.
  pub fn list_pass_names(&self) -> Vec<&'static str> {
    self.passes.iter().map(|pass| pass.pass.name).collect()
  }

  /// The culled passes' names, in the order they were declared.
  pub fn get_culled(&self) -> &[&'static str] {
    &self.culled
  }

  /// Render passes the raster passes share.
  pub fn get_render_pass_count(&self) -> usize {
    // Numbered as they open, so the last raster pass draws in the last of them.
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

  /// Where a transient texture lives; `None` for an import or a texture no surviving pass names.
  pub fn get_texture_slot(&self, texture: GraphTexture) -> Option<&TransientSlot<TransientTextureKey>> {
    self.texture_slots[texture.get_index()].as_ref()
  }

  /// Where a transient buffer lives; `None` for an import or a buffer no surviving pass names.
  pub fn get_buffer_slot(&self, buffer: GraphBuffer) -> Option<&TransientSlot<TransientBufferKey>> {
    self.buffer_slots[buffer.get_index()].as_ref()
  }

  /// What the compile made of the graph, for a person or a tool to read.
  pub fn describe(&self) -> GraphReport {
    GraphReport::of(self)
  }

  /// Records the frame: uploads what was pushed to the runtime's ring, draws the transients from its pool, resolves the
  /// imports from their bindings, and records each encode group into command buffers of its own, returned in order for
  /// one submit with those its passes handed over, with what each group cost the CPU. While the runtime's timer is
  /// timing, it stamps the start of each group and the end of each pass or render pass; call its `request` after the
  /// submit.
  ///
  /// # Errors
  ///
  /// Returns an error for an import a surviving pass names that is not bound, or bound to a resource of another size,
  /// format or too little usage; and for a frame dropped whole where wgpu refused any of its groups.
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

    // The frame's uniforms go up first, so the buffer they are bound from is the one they lie in.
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
      .map(|group| Self::count_stamps(&passes[group.passes.clone()]))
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
    let recorded: Vec<RecordedGroup> = batches
      .into_par_iter()
      .zip(groups.par_iter())
      .zip(stamps.par_iter_mut())
      .map(|((passes, group), stamps)| recorder.record(group, passes, stamps.as_mut()))
      .collect();
    let errors: Vec<String> = recorded.iter().filter_map(RecordedGroup::describe_error).collect();

    // A frame any group of which wgpu refused is dropped whole: what the others drew is of a frame never finished, and
    // the stamps it recorded are never submitted, so the timer takes none of them.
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

  /// Stamps a group writes when timed: one starting it, and one ending each pass or each run of passes sharing a
  /// render pass.
  fn count_stamps(passes: &[CompiledPass<'_>]) -> u32 {
    let ends: usize = passes
      .iter()
      .enumerate()
      .filter(|(index, pass)| {
        pass.render_pass.is_none() || *index == 0 || passes[*index - 1].render_pass != pass.render_pass
      })
      .count();

    1 + ends as u32
  }

  /// Resources of each key the pool holds at once for the frame.
  fn count_slots<K: Copy + Eq + Hash>(slots: &[Option<TransientSlot<K>>]) -> HashMap<K, usize> {
    let mut counts: HashMap<K, usize> = HashMap::new();

    for slot in slots.iter().flatten() {
      let count: &mut usize = counts.entry(slot.key).or_default();

      *count = (*count).max(slot.ordinal + 1);
    }

    counts
  }
}
