use xrf_renderer_core::{GraphPassTime, GraphReport, GraphTimer};

/// Frame graph figures for a viewport's report: the pass timer, from which its own times are taken, the window passes'
/// cost this round, the last described graph, and the number of pipelines created after the first frame.
pub(crate) struct ReportedGraph<'a> {
  pub timer: &'a mut GraphTimer,
  pub composition: &'a [GraphPassTime],
  pub graph: Option<&'a GraphReport>,
  pub late_pipelines: u32,
}
