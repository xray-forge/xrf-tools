use xrf_build_info::BuildInfo;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_run_host::GameRunHost;
use crate::session::game_load_request::GameLoadRequest;

/// What an opening is asked to open: the game `load` asks for, with the run's `host` when one was built, by the `build`
/// the run names, which the session's saves name.
pub(crate) struct GameOpeningRequest<P: GameLoadParts> {
  pub(crate) load: GameLoadRequest,
  /// The run's host; `None` until the first load built it.
  pub(crate) host: Option<GameRunHost<P>>,
  pub(crate) build: BuildInfo,
}
