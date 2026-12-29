use std::sync::Arc;

use uuid::Uuid;
use xrf_build_info::{BuildInfo, BuildKind};
use xrf_game_state::GameStaticData;

use crate::save::file::game_save_context::GameSaveContext;

/// Returns the build the tests' saves name: a clean local build of version 0.1.0 at a fixed commit, so a save's origin
/// is the same in every checkout and profile.
pub(crate) fn test_build() -> BuildInfo {
  BuildInfo {
    version: "0.1.0",
    kind: BuildKind::Local,
    commit: Some("0123456789abcdef0123456789abcdef01234567"),
    reference: Some("test"),
    is_dirty: false,
    built_at: None,
    target: None,
    rustc: None,
    profile: Some("test"),
    optimization: None,
    run_id: None,
  }
}

/// Creates the save context of a session started from spawn `all` with `static_data`, run by the test build.
pub fn save_context(static_data: &Arc<GameStaticData>) -> GameSaveContext {
  GameSaveContext::new(
    String::from("all"),
    Uuid::nil(),
    String::from("actor"),
    static_data,
    &test_build(),
  )
}
