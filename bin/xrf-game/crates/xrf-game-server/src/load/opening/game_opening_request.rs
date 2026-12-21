use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_cache::DerivedDataCache;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_run_host::GameRunHost;
use crate::session::game_load_request::GameLoadRequest;

/// What an opening is asked to open: the game `load` asks for, with the run's `host` when one was built, by the `build`
/// the run names, which the session's saves name. A host it builds keeps what levels derive in `derived_data`.
pub(crate) struct GameOpeningRequest<P: GameLoadParts> {
  pub(crate) load: GameLoadRequest,
  /// The run's host; `None` until the first load built it.
  pub(crate) host: Option<GameRunHost<P>>,
  pub(crate) build: BuildInfo,
  pub(crate) derived_data: Option<Arc<dyn DerivedDataCache>>,
}
