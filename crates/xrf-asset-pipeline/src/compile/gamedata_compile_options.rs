use std::path::PathBuf;

use xrf_job::JobHandle;

use crate::compile::gamedata_profile::GamedataProfile;
use crate::compile::gamedata_targets::GamedataTargets;

/// Options of a compile of a whole gamedata.
#[derive(Clone, Default)]
pub struct GamedataCompileOptions {
  pub job: JobHandle,
  /// Version of the tools, written to the record.
  pub tool: String,
  pub profile: GamedataProfile,
  /// Units to build; all of them when none is named.
  pub targets: GamedataTargets,
  /// Whether to delete gamedata files that no rawdata file gives, instead of reporting them.
  pub clean: bool,
  /// Whether to build and write nothing, and only report what is stale, orphaned or refused.
  pub check: bool,
  /// DXC's `dxcompiler.dll`, needed to trace level light on a GPU through D3D12. Without it only Vulkan is used.
  pub dxc: Option<PathBuf>,
}
