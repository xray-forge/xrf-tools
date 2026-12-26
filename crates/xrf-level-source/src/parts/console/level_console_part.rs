use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::console::LevelConsoleDefaults;
use crate::level::SelectedLevel;

/// Change event name of the console defaults part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_CONSOLE_PART: &str = "console";

/// Console lighting and exposure settings of the open level's game, `user.ltx` over the shipped defaults.
pub struct LevelConsolePart;

impl SessionPart for LevelConsolePart {
  type Value = XrfResult<Arc<LevelConsoleDefaults>>;

  const NAME: &'static str = LEVEL_CONSOLE_PART;

  // Two small configs, read faster than a pool job starts.
  const IS_POOLED: bool = false;
}

impl LevelConsolePart {
  /// Returns the open level's console settings, read on first request and kept.
  ///
  /// `user.ltx` is outside the mounted roots, so its edits are seen only on the next open.
  ///
  /// # Errors
  ///
  /// Returns the error of the shipped defaults, repeated on later requests.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<LevelConsoleDefaults>> {
    current.parts.get_or_record::<Self>(search, |search| {
      LevelConsoleDefaults::read(search, &current.roots)
        .map(Arc::new)
        .map_err(|error| XrfError::invalid(format!("Failed to read the game's console defaults: {error}")))
    })
  }
}
