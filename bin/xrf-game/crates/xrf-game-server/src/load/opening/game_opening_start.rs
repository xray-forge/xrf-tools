use xrf_build_info::BuildInfo;
use xrf_game_state::GameWorldStart;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_run_host::GameRunHost;
use crate::session::game_session_request::GameSessionRequest;

/// Input of a session's opening once the tree is mounted: the settled request, the run's host, the world, the parts
/// read from it and the build.
pub(crate) struct GameOpeningStart<P: GameLoadParts> {
  pub(crate) request: GameSessionRequest,
  pub(crate) host: GameRunHost<P>,
  pub(crate) world: GameWorldStart,
  pub(crate) start: P::Start,
  pub(crate) build: BuildInfo,
}
