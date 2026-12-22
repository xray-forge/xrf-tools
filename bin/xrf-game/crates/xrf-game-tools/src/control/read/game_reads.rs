use serde_json::Value;
use xrf_game_command::CommandSignature;

use crate::control::read::declared::game_control_alife_read::GameControlAlifeRead;
use crate::control::read::declared::game_control_events_read::GameControlEventsRead;
use crate::control::read::declared::game_control_falls_read::GameControlFallsRead;
use crate::control::read::declared::game_control_find_read::GameControlFindRead;
use crate::control::read::declared::game_control_frame_read::GameControlFrameRead;
use crate::control::read::declared::game_control_object_read::GameControlObjectRead;
use crate::control::read::declared::game_control_paths_read::GameControlPathsRead;
use crate::control::read::declared::game_control_sound_read::GameControlSoundRead;
use crate::control::read::declared::game_control_status_read::GameControlStatusRead;
use crate::control::read::declared::game_control_weather_read::GameControlWeatherRead;
use crate::control::read::game_read_entry::GameReadEntry;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Every read the control endpoint answers, in the order they are described: the one list a `read` request is
/// dispatched by and the game's description is written from. Each answers as JSON what a developer panel shows,
/// through the panel's own read.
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
        GameReadEntry::of::<GameControlPathsRead>(),
        GameReadEntry::of::<GameControlFallsRead>(),
        GameReadEntry::of::<GameControlFrameRead>(),
        GameReadEntry::of::<GameControlWeatherRead>(),
        GameReadEntry::of::<GameControlSoundRead>(),
      ],
    }
  }
}

impl GameReads {
  /// Runs the read named `name` over `line` with `given`, its arguments by name, refusing a name no read has.
  pub(crate) fn run(&self, name: &str, given: &Value, line: &mut GameReadLine<'_>) -> GameReadReply {
    match self.entries.iter().find(|entry| entry.signature.name == name) {
      Some(entry) => entry.run(line, given),
      None => GameReadReply::Now(Err(format!(
        "'{name}' is no read: one of {}",
        self.list_names().join(", ")
      ))),
    }
  }

  /// Each read's signature, in order.
  pub(crate) fn list_signatures(&self) -> Vec<CommandSignature> {
    self.entries.iter().map(|entry| entry.signature.clone()).collect()
  }

  fn list_names(&self) -> Vec<&'static str> {
    self.entries.iter().map(|entry| entry.signature.name).collect()
  }
}
