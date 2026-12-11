use std::path::PathBuf;

use xrf_job::JobHandle;

use crate::compile::gamedata_profile::GamedataProfile;
use crate::compile::gamedata_targets::GamedataTargets;

/// How a compile of a whole gamedata runs.
#[derive(Clone, Default)]
pub struct GamedataCompileOptions {
  pub job: JobHandle,
  /// The version of the tools the record names.
  pub tool: String,
  pub profile: GamedataProfile,
  /// The units to build; every one where they name none.
  pub targets: GamedataTargets,
  /// Delete the files of the gamedata no file of the rawdata gives, rather than name them.
  pub clean: bool,
  /// Build nothing and write nothing: only name what is stale, orphaned or refused.
  pub check: bool,
  /// DXC's `dxcompiler.dll`, with which a GPU traces the levels' light on D3D12; Vulkan alone without it.
  pub dxc: Option<PathBuf>,
}
