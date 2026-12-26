use std::sync::Arc;

use xrf_game_body::CreatureBody;
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_health::CreatureVisualConfig;

/// Reader of the hit settings in a visual's skeleton user data, as `CAI_Stalker::reload` reads `LL_UserData`.
///
/// `GameCaches::get_health_visuals` reads each visual once.
pub(crate) struct GameHealthVisuals<'a> {
  pub(crate) configs: &'a dyn ConfigSource,
}

impl GameHealthVisuals<'_> {
  /// Reads the hit settings of `body`'s visual; empty when its user data is missing or unreadable.
  ///
  /// Missing keys and unreadable user data are logged at debug level.
  pub(crate) fn read(&self, body: &CreatureBody) -> Arc<CreatureVisualConfig> {
    let Some(text) = body.model.get_user_data() else {
      return Arc::default();
    };
    let mut issues: ConfigIssues = ConfigIssues::default();
    let config: Arc<CreatureVisualConfig> = match self.configs.read_text(&body.visual, text) {
      Ok(user_data) => Arc::new(CreatureVisualConfig::read(
        self.configs.get_system(),
        &user_data,
        &mut issues,
      )),
      Err(error) => {
        issues.push_file(&body.visual, format!("user data does not read: {error}"));

        Arc::default()
      }
    };

    for issue in &issues {
      log::debug!("Health visual config: {issue}");
    }

    config
  }
}
