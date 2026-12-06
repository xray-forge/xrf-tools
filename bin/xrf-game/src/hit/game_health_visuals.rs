use std::collections::HashMap;
use std::sync::Arc;

use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_health::{CreatureVisualConfig, CreatureVisualConfigs};

use crate::hit::game_hit_boxes::GameHitBoxes;
use crate::host::game_configs::GameConfigs;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// What each walking creature's visual gives its hits, read once at a new game from the user data of the skeletons its
/// hit boxes came from, as `CAI_Stalker::reload` reads `LL_UserData`.
pub(crate) struct GameHealthVisuals;

impl GameHealthVisuals {
  /// Reads every walking creature of `object_visuals` with hit boxes, each visual once, its user data against
  /// `configs`. Missing keys and unreadable user data are counted at info level and listed at debug.
  pub(crate) fn read(
    object_visuals: &GameObjectVisuals,
    (hit_boxes, configs): (&GameHitBoxes, &GameConfigs),
  ) -> CreatureVisualConfigs {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let mut read: HashMap<&str, Arc<CreatureVisualConfig>> = HashMap::new();
    let mut visuals: CreatureVisualConfigs = CreatureVisualConfigs::default();

    for visual in object_visuals.iter().filter(|visual| visual.is_walked) {
      let Some((boxes, _)) = hit_boxes.get(visual.id) else {
        continue;
      };
      let config: &Arc<CreatureVisualConfig> = read.entry(&visual.visual).or_insert_with(|| {
        let Some(text) = boxes.get_user_data() else {
          return Arc::default();
        };

        match configs.read_user_data((&visual.visual, text)) {
          Ok(user_data) => Arc::new(CreatureVisualConfig::read(
            (configs.get_system(), &user_data),
            &mut issues,
          )),
          Err(error) => {
            issues.push_file(&visual.visual, format!("user data does not read: {error}"));

            Arc::default()
          }
        }
      });

      visuals.insert(visual.id, config);
    }

    log::info!(
      "Health: {} creatures' visuals weigh their hits, {} keys missing, listed at debug level",
      visuals.count(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Health visual config: {issue}");
    }

    visuals
  }
}
