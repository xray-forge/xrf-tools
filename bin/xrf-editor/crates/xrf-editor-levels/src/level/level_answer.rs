use std::convert::Infallible;
use std::fmt::Display;

use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_level_source::SelectedLevel;
use xrf_vfs::XraySearch;

use crate::level::SelectedLevels;

/// Answers open level queries on the application pool, searching the level's roots at its snapshot revision.
pub(crate) struct LevelAnswer;

impl LevelAnswer {
  /// Returns what `read` answers for the level `session_id` holds, with failures formatted for the page.
  ///
  /// # Errors
  ///
  /// Returns an error when no level is held, its roots cannot be searched, or `read` fails.
  pub(crate) async fn read<U: Send + Sync + 'static, E: Display>(
    levels: &SelectedLevels,
    assets: &AssetMountState,
    execution: &ExecutionState,
    session_id: SessionId,
    what: &str,
    read: impl FnOnce(&SessionSnapshot<SelectedLevel>, &XraySearch) -> Result<U, E> + Send + 'static,
  ) -> TauriResult<SessionSnapshot<U>> {
    let assets: AssetMountState = AssetMountState::clone(assets);

    levels
      .read_on_pool(execution, session_id, what, move |current| {
        read(current, &assets.search(&current.roots)?).map_err(|error| error.to_string())
      })
      .await
  }

  /// Returns what infallible `get` answers for the level `session_id` holds.
  ///
  /// # Errors
  ///
  /// Returns an error when no level is held or its roots cannot be searched.
  pub(crate) async fn get<U: Send + Sync + 'static>(
    levels: &SelectedLevels,
    assets: &AssetMountState,
    execution: &ExecutionState,
    session_id: SessionId,
    what: &str,
    get: impl FnOnce(&SessionSnapshot<SelectedLevel>, &XraySearch) -> U + Send + 'static,
  ) -> TauriResult<SessionSnapshot<U>> {
    Self::read(levels, assets, execution, session_id, what, move |current, search| {
      Ok::<U, Infallible>(get(current, search))
    })
    .await
  }
}
