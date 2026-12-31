/// Rule before it has a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlannedRule {
  /// Masks of the sounds that the rule is for, or the path of its one directory.
  pub(crate) paths: Vec<String>,
  pub(crate) is_directory: bool,
  /// Index of the settings that the rule gives.
  pub(crate) settings: usize,
  /// Index of the settings that its sounds have without it.
  pub(crate) inherited: usize,
}

impl PlannedRule {
  /// Cost of a rule besides its paths: it has a header and settings to read, where a path adds one name to a line.
  const COST: usize = 2;

  /// Measures how much `rules` are to read, to choose the shorter of two plans.
  pub(crate) fn measure_cost(rules: &[Self]) -> usize {
    rules.iter().map(|it| Self::COST + it.paths.len()).sum()
  }
}
