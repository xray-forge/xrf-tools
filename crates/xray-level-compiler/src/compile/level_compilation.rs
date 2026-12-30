use xrf_collections::BTreeMap;

use crate::compile::level_compile_report::LevelCompileReport;

/// Result of a compile in memory: the files its steps wrote, by path in the level's directory with `/` separators.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelCompilation {
  pub files: BTreeMap<String, Vec<u8>>,
  pub report: LevelCompileReport,
}
