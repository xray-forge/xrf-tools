use std::sync::Arc;

use xrf_game_body::{CreatureBodies, CreatureBody};
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_health::{CreatureVisualConfig, CreatureVisualConfigs};

use crate::host::game_configs::GameConfigs;

/// What each visual a creature wears gives its hits, read from the user data of the skeleton its body came from as
/// `CAI_Stalker::reload` reads `LL_UserData`, the first time a creature wearing it gains a body.
pub(crate) struct GameHealthVisuals<'a> {
  pub(crate) configs: &'a GameConfigs,
}

impl GameHealthVisuals<'_> {
  /// Gives `visuals` what each visual of the bodies given on `tick` gives, every visual once. Missing keys and
  /// unreadable user data are listed at debug level.
  pub(crate) fn read_new(&self, (bodies, tick): (&CreatureBodies, u64), visuals: &mut CreatureVisualConfigs) {
    for (_, body) in bodies.get_bodies().iter_changed_since(tick) {
      if !visuals.contains(&body.visual) {
        let config: Arc<CreatureVisualConfig> = self.read(body);

        visuals.insert(&body.visual, &config);
      }
    }
  }

  /// What `body`'s visual gives its creatures' hits; nothing for a visual carrying no user data or user data that does
  /// not read.
  fn read(&self, body: &CreatureBody) -> Arc<CreatureVisualConfig> {
    let Some(text) = body.hit_boxes.get_user_data() else {
      return Arc::default();
    };
    let mut issues: ConfigIssues = ConfigIssues::default();
    let config: Arc<CreatureVisualConfig> = match self.configs.read_user_data((&*body.visual, text)) {
      Ok(user_data) => Arc::new(CreatureVisualConfig::read(
        (self.configs.get_system(), &user_data),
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
