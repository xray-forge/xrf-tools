use crate::bridge::game_attached::GameAttached;
use crate::bridge::game_channel::GameChannel;
use crate::bridge::game_child::GameChild;

/// Driven game: a child the bridge started, or an attached hand-started game.
pub(crate) enum GameLink {
  /// Bridge-started game, quit on release.
  Child(GameChild),
  /// Hand-started game, left running on release.
  Attached(GameAttached),
}

impl GameLink {
  /// Returns whether the game can still be asked: a running child, or an attached game until a request finds it gone.
  pub(crate) fn is_running(&mut self) -> bool {
    match self {
      Self::Child(child) => child.is_running(),
      Self::Attached(_) => true,
    }
  }

  /// Returns the process id, which ends its log's name.
  pub(crate) fn get_process(&self) -> u32 {
    match self {
      Self::Child(child) => child.get_process(),
      Self::Attached(attached) => attached.attach.process,
    }
  }

  /// Returns the line protocol channel.
  pub(crate) fn get_channel_mut(&mut self) -> &mut GameChannel {
    match self {
      Self::Child(child) => &mut child.channel,
      Self::Attached(attached) => &mut attached.channel,
    }
  }
}
