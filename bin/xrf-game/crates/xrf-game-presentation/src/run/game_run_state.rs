use xrf_game_server::GameFlowStage;
use xrf_renderer_contract::RenderDeviceReport;

use crate::run::game_run_game::GameRunGame;
use crate::run::game_run_settings::GameRunSettings;

/// State a run last stood in. A run without a window keeps none.
#[derive(Clone, Debug, Default)]
pub(crate) struct GameRunState {
  /// Stage of the game's flow; `None` before play began.
  pub(crate) flow: Option<GameFlowStage>,
  /// Running game; `None` while none runs.
  pub(crate) game: Option<GameRunGame>,
  /// GPU that draws the view, or that did until it was lost; `None` before one is started.
  pub(crate) device: Option<RenderDeviceReport>,
  /// Settings; `None` before play began.
  pub(crate) settings: Option<GameRunSettings>,
  /// Whether loads read and write the caches; `None` before the run decided.
  pub(crate) is_caching: Option<bool>,
}
