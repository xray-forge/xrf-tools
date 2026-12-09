use std::hash::Hash;

use serde::Serialize;
use xrf_collections::HashMap;

use crate::graph::compile::{CompiledGraph, CompiledPass, TransientSlot};
use crate::graph::frame_graph::FrameGraph;
use crate::graph::report::graph_pass_kind::GraphPassKind;
use crate::graph::report::graph_pass_report::GraphPassReport;
use crate::graph::report::graph_texture_report::GraphTextureReport;
use crate::graph::report::graph_transient_report::GraphTransientReport;
use crate::graph::resource::GraphTexture;

/// What a compile made of a frame graph: the passes that run and where, those culled, every texture the graph names,
/// and the transients and the pooled resources they share.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphReport {
  pub passes: Vec<GraphPassReport>,
  pub culled: Vec<String>,
  pub groups: Vec<String>,
  pub render_pass_count: usize,
  /// Each texture the graph names, imported or transient, in the order they were named.
  pub textures: Vec<GraphTextureReport>,
  pub transients: Vec<GraphTransientReport>,
  /// Bytes the transients would take apart.
  pub transient_bytes: u64,
  /// Pooled textures and buffers the transients share, and the bytes those take.
  pub pooled_count: usize,
  pub pooled_bytes: u64,
}

impl GraphReport {
  /// What compiling made of `graph`.
  pub(crate) fn of(graph: &CompiledGraph<'_>) -> Self {
    let texture_bytes = |index: usize| -> u64 { graph.textures[index].descriptor.get_byte_size() };
    let buffer_bytes = |index: usize| -> u64 { graph.buffers[index].descriptor.size };
    let textures = graph.texture_slots.iter().enumerate().filter_map(|(index, slot)| {
      slot.map(|slot| GraphTransientReport {
        label: graph.textures[index].descriptor.label.to_string(),
        is_texture: true,
        ordinal: slot.ordinal,
        first: slot.first,
        last: slot.last,
        bytes: texture_bytes(index),
      })
    });
    let buffers = graph.buffer_slots.iter().enumerate().filter_map(|(index, slot)| {
      slot.map(|slot| GraphTransientReport {
        label: graph.buffers[index].descriptor.label.to_string(),
        is_texture: false,
        ordinal: slot.ordinal,
        first: slot.first,
        last: slot.last,
        bytes: buffer_bytes(index),
      })
    });
    let transients: Vec<GraphTransientReport> = textures.chain(buffers).collect();
    let pooled: Vec<u64> = [
      Self::list_pooled(&graph.texture_slots, texture_bytes),
      Self::list_pooled(&graph.buffer_slots, buffer_bytes),
    ]
    .concat();

    Self {
      passes: graph
        .passes
        .iter()
        .enumerate()
        .map(|(position, pass)| Self::describe_pass(graph, position, pass))
        .collect(),
      culled: graph.culled.iter().map(|name| name.to_string()).collect(),
      groups: graph.groups.iter().map(|group| group.name.to_string()).collect(),
      render_pass_count: graph.get_render_pass_count(),
      textures: graph
        .textures
        .iter()
        .map(|texture| GraphTextureReport {
          label: texture.descriptor.label.to_string(),
          owner: texture.owner,
          tags: texture.tags.clone(),
        })
        .collect(),
      transient_bytes: transients.iter().map(|transient| transient.bytes).sum(),
      pooled_count: pooled.len(),
      pooled_bytes: pooled.iter().sum(),
      transients,
    }
  }

  fn describe_pass(graph: &CompiledGraph<'_>, position: usize, pass: &CompiledPass<'_>) -> GraphPassReport {
    GraphPassReport {
      name: pass.pass.name.to_string(),
      kind: GraphPassKind::of(&pass.pass.work),
      group: graph
        .groups
        .iter()
        .find(|group| group.passes.contains(&position))
        .map_or(FrameGraph::DEFAULT_GROUP, |group| group.name)
        .to_string(),
      owner: pass.pass.owner,
      render_pass: pass.render_pass,
      reads: pass.pass.list_texture_reads().map(GraphTexture::get_index).collect(),
      writes: pass.pass.list_texture_writes().map(GraphTexture::get_index).collect(),
      tags: pass.pass.tags.clone(),
    }
  }

  /// The bytes of each pooled resource `slots` share, as `bytes_of` sizes the transients in them.
  fn list_pooled<K: Copy + Eq + Hash>(slots: &[Option<TransientSlot<K>>], bytes_of: impl Fn(usize) -> u64) -> Vec<u64> {
    let pooled: HashMap<(K, usize), u64> = slots
      .iter()
      .enumerate()
      .filter_map(|(index, slot)| slot.map(|slot| ((slot.key, slot.ordinal), bytes_of(index))))
      .collect();

    pooled.into_values().collect()
  }
}
