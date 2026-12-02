use serde::Serialize;
use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};

/// A-Life event kind with its values, written as `kind` plus its own fields beside the event's tick and object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum GameAlifeEventKindReading {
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

  /// Describes the kind briefly, as panel rows and console lines show it: `switched online`.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Switched { direction } => format!("switched {direction}"),
    }
  }
}
