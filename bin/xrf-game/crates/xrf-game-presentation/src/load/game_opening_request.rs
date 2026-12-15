use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_game_state::GameLoadRequest;

use crate::load::game_presentation_host::GamePresentationHost;

/// What an opening is asked to open: the game `load` asks for, with the run's `host` when one was built, by the `build`
/// the run names, which the session's saves name.
pub(crate) struct GameOpeningRequest {
  pub(crate) load: GameLoadRequest,
  /// The run's host; `None` until the first load built it.
  pub(crate) host: Option<Arc<GamePresentationHost>>,
  pub(crate) build: BuildInfo,
}
