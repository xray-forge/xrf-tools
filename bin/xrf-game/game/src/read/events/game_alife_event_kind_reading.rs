use serde::Serialize;
use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};

/// What kind of event A-Life told, with the values that kind carries, as an agent reads it beside the event's tick and
/// object: written as its `kind` and its own fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum GameAlifeEventKindReading {
  /// The object went online or offline.
  Switched {
    /// `online` or `offline`.
    direction: &'static str,
  },
}

impl GameAlifeEventKindReading {
  /// The kind of `event` with what it carries.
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

  /// The kind and what it carries in a few words, as a panel row and a console line show it: `switched online`.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Switched { direction } => format!("switched {direction}"),
    }
  }
}
