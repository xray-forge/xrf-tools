use serde::{Deserialize, Serialize};
use xrf_renderer_core::{GraphOwner, GraphReport};

use crate::report::graph::render_graph_pass::RenderGraphPass;
use crate::report::graph::render_graph_transient::RenderGraphTransient;

/// Compiled frame graph of a viewport's frame.
///
/// `passes` holds the viewport's passes and the window's in running order; the other fields cover the whole frame, and
/// `culled` names its dropped passes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderGraphReport {
  pub passes: Vec<RenderGraphPass>,
  pub culled: Vec<String>,
  pub groups: Vec<String>,
  /// Number of render passes in the whole frame.
  pub render_pass_count: u32,
  pub transients: Vec<RenderGraphTransient>,
  /// Bytes the transients would take without sharing; the pooled fields count the resources they share and the bytes of
  /// those.
  pub transient_bytes: u64,
  pub pooled_count: u32,
  pub pooled_bytes: u64,
}

impl RenderGraphReport {
  /// Returns a frame's report for one viewport: the passes of `owner` and those of the frame itself.
  pub fn of(report: &GraphReport, owner: GraphOwner) -> Self {
    Self {
      passes: report
        .passes
        .iter()
        .filter(|pass| pass.owner == owner || pass.owner == GraphOwner::Frame)
        .map(|pass| RenderGraphPass {
          name: pass.name.clone(),
          kind: pass.kind.into(),
          group: pass.group.clone(),
          render_pass: pass.render_pass.map(|it| it as u32),
        })
        .collect(),
      culled: report.culled.clone(),
      groups: report.groups.clone(),
      render_pass_count: report.render_pass_count as u32,
      transients: report
        .transients
        .iter()
        .map(|transient| RenderGraphTransient {
          label: transient.label.clone(),
          is_texture: transient.is_texture,
          ordinal: transient.ordinal as u32,
          first: transient.first as u32,
          last: transient.last as u32,
          bytes: transient.bytes,
        })
        .collect(),
      transient_bytes: report.transient_bytes,
      pooled_count: report.pooled_count as u32,
      pooled_bytes: report.pooled_bytes,
    }
  }
}
