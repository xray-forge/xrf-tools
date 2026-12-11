use std::path::PathBuf;

use xrf_job::JobHandle;

use crate::compile::gamedata_profile::GamedataProfile;

/// How a compile of a whole gamedata runs.
#[derive(Clone, Default)]
pub struct GamedataCompileOptions {
  pub job: JobHandle,
  /// The version of the tools the record names.
  pub tool: String,
  pub profile: GamedataProfile,
  /// Delete the files of the gamedata no file of the rawdata gives, rather than name them.
  pub clean: bool,
  /// DXC's `dxcompiler.dll`, with which a GPU traces the levels' light on D3D12; Vulkan alone without it.
  pub dxc: Option<PathBuf>,
}
