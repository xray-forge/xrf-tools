use serde_json::Value;
use xrf_game_command::CommandSignature;

use crate::control::read::declared::game_control_alife_read::GameControlAlifeRead;
use crate::control::read::declared::game_control_damage_events_read::GameControlDamageEventsRead;
use crate::control::read::declared::game_control_damage_table_read::GameControlDamageTableRead;
use crate::control::read::declared::game_control_effect_events_read::GameControlEffectEventsRead;
use crate::control::read::declared::game_control_effects_read::GameControlEffectsRead;
use crate::control::read::declared::game_control_events_read::GameControlEventsRead;
use crate::control::read::declared::game_control_falls_read::GameControlFallsRead;
use crate::control::read::declared::game_control_find_read::GameControlFindRead;
use crate::control::read::declared::game_control_frame_read::GameControlFrameRead;
use crate::control::read::declared::game_control_navigation_read::GameControlNavigationRead;
use crate::control::read::declared::game_control_object_read::GameControlObjectRead;
use crate::control::read::declared::game_control_paths_read::GameControlPathsRead;
use crate::control::read::declared::game_control_quests_read::GameControlQuestsRead;
use crate::control::read::declared::game_control_relation_read::GameControlRelationRead;
use crate::control::read::declared::game_control_sound_read::GameControlSoundRead;
use crate::control::read::declared::game_control_state_machine_read::GameControlStateMachineRead;
use crate::control::read::declared::game_control_state_machines_read::GameControlStateMachinesRead;
use crate::control::read::declared::game_control_status_read::GameControlStatusRead;
use crate::control::read::declared::game_control_weather_read::GameControlWeatherRead;
use crate::control::read::game_read_entry::GameReadEntry;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Every read the control endpoint answers, in description order.
///
/// `read` requests are dispatched from this list and the game's description is written from it. Each read returns as
/// JSON what a developer panel shows, through the panel's own read.
pub(crate) struct GameReads {
  entries: Vec<GameReadEntry>,
}

impl Default for GameReads {
  fn default() -> Self {
    Self {
      entries: vec![
        GameReadEntry::of::<GameControlStatusRead>(),
        GameReadEntry::of::<GameControlAlifeRead>(),
        GameReadEntry::of::<GameControlEventsRead>(),
        GameReadEntry::of::<GameControlFindRead>(),
        GameReadEntry::of::<GameControlObjectRead>(),
        GameReadEntry::of::<GameControlRelationRead>(),
        GameReadEntry::of::<GameControlPathsRead>(),
        GameReadEntry::of::<GameControlFallsRead>(),
        GameReadEntry::of::<GameControlEffectsRead>(),
        GameReadEntry::of::<GameControlEffectEventsRead>(),
        GameReadEntry::of::<GameControlDamageEventsRead>(),
        GameReadEntry::of::<GameControlDamageTableRead>(),
        GameReadEntry::of::<GameControlNavigationRead>(),
        GameReadEntry::of::<GameControlQuestsRead>(),
        GameReadEntry::of::<GameControlStateMachinesRead>(),
        GameReadEntry::of::<GameControlStateMachineRead>(),
        GameReadEntry::of::<GameControlFrameRead>(),
        GameReadEntry::of::<GameControlWeatherRead>(),
        GameReadEntry::of::<GameControlSoundRead>(),
      ],
    }
  }
}

impl GameReads {
  /// Runs the read `name` over `line` with arguments `given` by name, refusing an unknown name.
  pub(crate) fn run(&self, name: &str, given: &Value, line: &mut GameReadLine<'_>) -> GameReadReply {
    match self.entries.iter().find(|entry| entry.signature.name == name) {
      Some(entry) => entry.run(line, given),
      None => GameReadReply::Now(Err(format!(
        "'{name}' is no read: one of {}",
        self.list_names().join(", ")
      ))),
    }
  }

  /// Lists the reads' signatures in order.
  pub(crate) fn list_signatures(&self) -> Vec<CommandSignature> {
    self.entries.iter().map(|entry| entry.signature.clone()).collect()
  }

  fn list_names(&self) -> Vec<&'static str> {
    self.entries.iter().map(|entry| entry.signature.name).collect()
  }
}
