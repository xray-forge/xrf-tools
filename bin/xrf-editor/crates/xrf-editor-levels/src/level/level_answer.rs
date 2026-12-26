use std::convert::Infallible;
use std::fmt::Display;

use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_level_source::SelectedLevel;
use xrf_vfs::XraySearch;

use crate::level::SelectedLevels;

/// Runs queries of an open level on the application pool, with a search of the level's roots.
pub(crate) struct LevelAnswer;

impl LevelAnswer {
  /// Returns the result of `read` for the level of `session_id`, with failures formatted for the page.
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

  /// Returns the result of the infallible `get` for the level of `session_id`.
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
