use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameWindowMode {
  /// Framed, movable and resizable window at the configured size.
  Windowed,
  /// Borderless over the whole display at its mode.
  #[default]
  Fullscreen,
}
