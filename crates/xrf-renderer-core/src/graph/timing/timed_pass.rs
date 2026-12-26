use crate::graph::graph_owner::GraphOwner;

/// Timed pass of an owner: one pass's name, or the names merged into one render pass.
#[derive(Clone, Debug)]
pub(crate) struct TimedPass {
  pub owner: GraphOwner,
  pub passes: Vec<&'static str>,
}

impl TimedPass {
  /// Separator of merged passes' names in reported timings.
  const SEPARATOR: &'static str = " + ";

  /// Returns the reported name: the passes' names joined.
  pub(crate) fn to_name(&self) -> String {
    self.passes.join(Self::SEPARATOR)
  }
}
