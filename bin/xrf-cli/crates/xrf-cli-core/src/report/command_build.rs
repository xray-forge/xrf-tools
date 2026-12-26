use serde::Serialize;
use xrf_build_info::{BuildInfo, BuildKind};

/// Build of the binary that ran, with only the fields needed to compare two runs; `--version` prints the rest.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CommandBuild {
  version: &'static str,
  kind: BuildKind,
  #[serde(skip_serializing_if = "Option::is_none")]
  commit: Option<&'static str>,
  /// Whether the binary was built from a working tree with uncommitted changes.
  is_dirty: bool,
  #[serde(skip_serializing_if = "Option::is_none")]
  profile: Option<&'static str>,
  /// CI run that built the binary, absent from a local build.
  #[serde(skip_serializing_if = "Option::is_none")]
  run_id: Option<&'static str>,
}

impl From<&BuildInfo> for CommandBuild {
  fn from(build: &BuildInfo) -> Self {
    Self {
      version: build.version,
      kind: build.kind,
      commit: build.commit,
      is_dirty: build.is_dirty,
      profile: build.profile,
      run_id: build.run_id,
    }
  }
}
