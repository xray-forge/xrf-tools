use serde::Serialize;
use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};

/// Kind of an A-Life event, serialized as `kind` with its own fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GameAlifeEventKindReading {
  /// Object went online or offline.
  Switched {
    /// `online` or `offline`.
    direction: &'static str,
  },
}

impl GameAlifeEventKindReading {
  /// Creates the kind reading of `event`.
  pub(crate) fn of(event: &AlifeEvent) -> Self {
    match event {
      AlifeEvent::Switched { direction, .. } => Self::Switched {
        direction: match direction {
          AlifeSwitchDirection::Online => "online",
          AlifeSwitchDirection::Offline => "offline",
        },
      },
    }
  }

  /// Describes the kind, as `switched online`.
  pub fn describe(&self) -> String {
    match self {
      Self::Switched { direction } => format!("switched {direction}"),
    }
  }
}
