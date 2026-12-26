use xrf_game_contract::{MovementInputKind, MovementInputState};

use crate::layer::game_player_sent::GamePlayerSent;
use crate::layer::game_player_taken::GamePlayerTaken;

/// Keys the actor holds, for deciding whether a release must be sent.
///
/// It is the state of the latest frame with the inputs sent since applied. So a refused input changes nothing, keys
/// held by a replay count, and a release is not sent twice. An input is kept until the frames are
/// [`Self::TAKEN_WITHIN`] ticks past its send, by when the loop has taken it, or until the first step after a pause.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerHeld {
  /// Inputs the latest frame may not hold yet, in send order.
  sent: Vec<GamePlayerSent>,
}

impl GamePlayerHeld {
  /// Ticks after the send-time frame within which the loop takes an input.
  const TAKEN_WITHIN: u64 = 2;

  /// Records `kind`, sent when the latest frame was at `tick`.
  pub(crate) fn note(&mut self, kind: MovementInputKind, tick: u64) {
    self.sent.push(GamePlayerSent { tick, kind });
  }

  /// Forgets every sent input after the loop's state was replaced.
  ///
  /// The new frames may have earlier ticks, which would keep the inputs far too long.
  pub(crate) fn forget(&mut self) {
    self.sent.clear();
  }

  /// Returns whether the actor holds any key, in the state `taken` with the later inputs applied.
  ///
  /// It drops the inputs `taken` certainly includes.
  pub(crate) fn is_any_held(&mut self, taken: Option<GamePlayerTaken>) -> bool {
    let GamePlayerTaken { tick, held, .. } = taken.unwrap_or_default();
    let mut held: MovementInputState = held;

    self.sent.retain(|sent| sent.tick + Self::TAKEN_WITHIN > tick);

    for sent in &self.sent {
      held.apply(sent.kind);
    }

    held.is_any_held()
  }
}
