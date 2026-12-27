use crate::condition::condition_term_report::ConditionTermReport;

/// Answer of a condition with that of each term, in the order written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionReport {
  pub holds: bool,
  pub terms: Vec<ConditionTermReport>,
}
