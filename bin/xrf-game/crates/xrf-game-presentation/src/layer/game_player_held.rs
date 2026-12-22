use xrf_game_contract::{MovementInputKind, MovementInputState};

use crate::layer::game_player_sent::GamePlayerSent;
use crate::layer::game_player_taken::GamePlayerTaken;

/// Actor input as play knows it for release decisions: what the loop took by its latest frame, with inputs sent since
/// played over it. So refused input changes nothing, replay-held keys count, and a pending release is not resent. An
/// input is kept until a frame [`Self::TAKEN_WITHIN`] ticks past its send, since the loop takes it within that, or at
/// the first step after a pause.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerHeld {
  /// Inputs sent that the latest frame may not hold yet, in send order.
  sent: Vec<GamePlayerSent>,
}

impl GamePlayerHeld {
  /// Ticks past the send-time frame by which the loop takes an input.
  const TAKEN_WITHIN: u64 = 2;

  /// Records `kind`, sent when the latest frame stood at `tick`.
  pub(crate) fn note(&mut self, kind: MovementInputKind, tick: u64) {
    self.sent.push(GamePlayerSent { tick, kind });
  }

  /// Forgets every input sent, as the loop's state was replaced: its frames may stand at earlier ticks, which would
  /// keep them for as long as it had played on.
  pub(crate) fn forget(&mut self) {
    self.sent.clear();
  }

  /// Returns whether the actor holds any key per `taken` with later inputs over it; inputs `taken` certainly holds are
  /// dropped.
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
