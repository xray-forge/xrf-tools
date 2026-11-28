use log::Level;

/// One record a tail kept: its level, its target (the module that logged it, as `xrf_game::session::game_session`) and
/// its message, as the record's arguments write it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogEntry {
  pub level: Level,
  pub target: String,
  pub message: String,
}
