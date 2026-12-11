use std::collections::BTreeMap;

use crate::compile::level_compile_report::LevelCompileReport;

/// A level compiled in memory: the files its steps wrote, by their paths in its directory with `/` between directories,
/// and what ran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelCompilation {
  pub files: BTreeMap<String, Vec<u8>>,
  pub report: LevelCompileReport,
}
